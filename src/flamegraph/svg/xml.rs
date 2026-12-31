//! Writes XML into a buffer, with or without line breaks.

use std::io::{self, Write};

use super::super::color::Color;
use crate::util::number::{fixed, integer, FLUSH};

/// The output: a buffer in front of the caller's writer.
pub(super) struct Xml<W> {
    pub(super) out: Vec<u8>,
    writer: W,
    pretty: bool,
    level: usize,
}

impl<W: Write> Xml<W> {
    pub(super) fn new(writer: W, pretty: bool) -> Self {
        Self { out: Vec::with_capacity(FLUSH * 2), writer, pretty, level: 0 }
    }

    /// Starts an element, comment or closing tag: on a new line in the pretty form.
    pub(super) fn line(&mut self) -> &mut Self {
        if self.pretty {
            self.out.push(b'\n');
            self.out.resize(self.out.len() + 4 * self.level, b' ');
        }
        self
    }

    /// Starts an element that will have children.
    pub(super) fn open(&mut self) -> &mut Self {
        self.line();
        self.level += 1;
        self
    }

    /// Writes the closing tag of an element that was started with [`Xml::open`].
    pub(super) fn close(&mut self, tag: &str) {
        self.level -= 1;
        self.line().raw(tag);
    }

    pub(super) fn raw(&mut self, text: &str) -> &mut Self {
        self.out.extend_from_slice(text.as_bytes());
        self
    }

    pub(super) fn text(&mut self, text: &str) -> &mut Self {
        escape(&mut self.out, text);
        self
    }

    pub(super) fn int(&mut self, n: usize) -> &mut Self {
        integer(&mut self.out, n as u64);
        self
    }

    pub(super) fn fixed<const DECIMALS: usize>(&mut self, value: f64) -> &mut Self {
        fixed::<DECIMALS>(&mut self.out, value);
        self
    }

    /// `rgb(r,g,b)`
    pub(super) fn rgb(&mut self, color: Color) -> &mut Self {
        self.raw("rgb(").int(color.r.into()).raw(",").int(color.g.into()).raw(",");
        self.int(color.b.into()).raw(")")
    }

    /// Hands a full buffer to the writer.
    pub(super) fn flush_if_full(&mut self) -> io::Result<()> {
        if self.out.len() >= FLUSH {
            self.writer.write_all(&self.out)?;
            self.out.clear();
        }
        Ok(())
    }

    pub(super) fn finish(mut self) -> io::Result<()> {
        self.writer.write_all(&self.out)?;
        self.writer.flush()
    }
}

/// Escapes the five characters with a meaning in XML.
pub(super) fn escape(out: &mut Vec<u8>, text: &str) {
    let mut done = 0;
    for (at, byte) in text.bytes().enumerate() {
        let entity: &[u8] = match byte {
            b'&' => b"&amp;",
            b'<' => b"&lt;",
            b'>' => b"&gt;",
            b'"' => b"&quot;",
            b'\'' => b"&apos;",
            _ => continue,
        };
        out.extend_from_slice(&text.as_bytes()[done..at]);
        out.extend_from_slice(entity);
        done = at + 1;
    }
    out.extend_from_slice(&text.as_bytes()[done..]);
}
