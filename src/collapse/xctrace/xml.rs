//! The little XML that a profile needs: tags and attributes. Text, comments, declarations and
//! CDATA sections are skipped.

use std::borrow::Cow;
use std::io;

use crate::util::invalid;

pub(super) enum Event<'a> {
    Start { name: &'a str, attributes: &'a str, empty: bool },
    End { name: &'a str },
    Eof,
}

pub(super) struct Xml<'a> {
    rest: &'a str,
    open: Vec<&'a str>,
}

fn broken(detail: &str) -> io::Error {
    invalid(format!("Read xml event failed: {detail}"))
}

const SKIPPED: [(&str, &str); 4] =
    [("<!--", "-->"), ("<![CDATA[", "]]>"), ("<?", "?>"), ("<!", ">")];

impl<'a> Xml<'a> {
    pub(super) fn new(text: &'a str) -> Self {
        Self { rest: text, open: Vec::new() }
    }

    pub(super) fn next(&mut self) -> io::Result<Event<'a>> {
        loop {
            let Some(at) = memchr::memchr(b'<', self.rest.as_bytes()) else {
                return Ok(Event::Eof);
            };
            self.rest = &self.rest[at..];
            let Some((_, end)) = SKIPPED.iter().find(|(start, _)| self.rest.starts_with(start))
            else {
                break;
            };
            self.skip_past(end)?;
        }
        let end = tag_end(self.rest).ok_or_else(|| broken("a tag without its end"))?;
        let tag = &self.rest[1..end];
        self.rest = &self.rest[end + 1..];
        if let Some(name) = tag.strip_prefix('/') {
            let name = name.trim_end();
            return match self.open.pop() {
                Some(open) if open == name => Ok(Event::End { name }),
                Some(open) => Err(broken(&format!("expected </{open}>, found </{name}>"))),
                None => Err(broken(&format!("</{name}> closes nothing"))),
            };
        }
        let (tag, empty) = tag.strip_suffix('/').map_or((tag, false), |tag| (tag, true));
        let (name, attributes) =
            tag.split_once(|c: char| c.is_ascii_whitespace()).unwrap_or((tag, ""));
        if !empty {
            self.open.push(name);
        }
        Ok(Event::Start { name, attributes, empty })
    }

    fn skip_past(&mut self, end: &str) -> io::Result<()> {
        let at = self.rest.find(end).ok_or_else(|| broken(&format!("missing {end}")))?;
        self.rest = &self.rest[at + end.len()..];
        Ok(())
    }
}

/// The `>` that ends a tag; one inside quotes does not.
fn tag_end(text: &str) -> Option<usize> {
    let text = text.as_bytes();
    let mut at = 0;
    loop {
        at += memchr::memchr3(b'>', b'"', b'\'', &text[at..])?;
        if text[at] == b'>' {
            return Some(at);
        }
        at += memchr::memchr(text[at], &text[at + 1..])? + 2;
    }
}

/// The raw value of an attribute.
pub(super) fn attribute<'a>(mut attributes: &'a str, wanted: &str) -> Option<&'a str> {
    loop {
        let equals = memchr::memchr(b'=', attributes.as_bytes())?;
        let (name, rest) = (&attributes[..equals], attributes[equals + 1..].trim_start());
        let quote = rest.bytes().next().filter(|byte| matches!(byte, b'"' | b'\''))?;
        let end = memchr::memchr(quote, &rest.as_bytes()[1..])? + 1;
        // Tags have a few short attributes; the last word before `=` is the name.
        let name = name.trim_end();
        let before = name.strip_suffix(wanted);
        if before.is_some_and(|before| before.is_empty() || before.ends_with(char::is_whitespace)) {
            return Some(&rest[1..end]);
        }
        attributes = &rest[end + 1..];
    }
}

/// Decodes the five named entities and character numbers.
pub(super) fn unescape(text: &str) -> io::Result<Cow<'_, str>> {
    if !text.contains('&') {
        return Ok(Cow::Borrowed(text));
    }
    let mut out = String::with_capacity(text.len());
    let mut parts = text.split('&');
    out.push_str(parts.next().unwrap_or_default());
    for part in parts {
        let decoded = part.split_once(';').and_then(|(entity, rest)| Some((decode(entity)?, rest)));
        let (character, rest) =
            decoded.ok_or_else(|| broken(&format!("unknown entity in {text:?}")))?;
        out.push(character);
        out.push_str(rest);
    }
    Ok(Cow::Owned(out))
}

fn decode(entity: &str) -> Option<char> {
    match entity {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => {
            let number = entity.strip_prefix('#')?;
            let code = match number.strip_prefix('x') {
                Some(hex) => u32::from_str_radix(hex, 16),
                None => number.parse(),
            };
            char::from_u32(code.ok()?)
        }
    }
}
