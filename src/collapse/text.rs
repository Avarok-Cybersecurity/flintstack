//! Line reading shared by the smaller formats.

use std::io::{self, BufRead};

use crate::util::{lines, not_utf8};

/// The whole input as lines without their line breaks; bytes that are not UTF-8 are replaced.
pub(super) fn read_lossy<R: BufRead>(mut reader: R) -> io::Result<String> {
    let mut bytes = Vec::new();
    reader.read_to_end(&mut bytes)?;
    Ok(String::from_utf8(bytes)
        .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()))
}

/// Hands every line to `take`, up to the first one that is not UTF-8.
pub(super) fn for_lines(
    block: &[u8],
    mut take: impl FnMut(&str) -> io::Result<()>,
) -> io::Result<()> {
    let valid = match std::str::from_utf8(block) {
        Ok(text) => return unbroken(text).try_for_each(take),
        Err(e) => &block[..e.valid_up_to()],
    };
    let whole = &valid[..memchr::memrchr(b'\n', valid).map_or(0, |at| at + 1)];
    unbroken(std::str::from_utf8(whole).unwrap_or_default()).try_for_each(&mut take)?;
    Err(not_utf8())
}

/// Like `text.lines()`.
fn unbroken(text: &str) -> impl Iterator<Item = &str> {
    lines(text).map(|line| match line.strip_suffix('\n') {
        Some(line) => line.strip_suffix('\r').unwrap_or(line),
        None => line,
    })
}

/// The stack of open frames of a format that shows depth by indentation.
#[derive(Default)]
pub(super) struct Path {
    text: String,
    ends: Vec<usize>,
}

impl Path {
    /// Replaces everything from `level` on by `frame`. `false` if a level is missing.
    pub(super) fn set(&mut self, level: usize, frame: &str) -> bool {
        if level > self.ends.len() {
            return false;
        }
        self.ends.truncate(level);
        self.text.truncate(self.ends.last().copied().unwrap_or(0));
        if level > 0 {
            self.text.push(';');
        }
        self.text.push_str(frame);
        self.ends.push(self.text.len());
        true
    }

    /// Removes the last frame.
    pub(super) fn pop(&mut self) {
        self.ends.pop();
        self.text.truncate(self.ends.last().copied().unwrap_or(0));
    }

    pub(super) fn len(&self) -> usize {
        self.ends.len()
    }

    pub(super) fn as_str(&self) -> &str {
        &self.text
    }
}
