//! Line reading shared by the smaller formats.

use std::io::{self, BufRead};

/// The whole input as lines without their line breaks; bytes that are not UTF-8 are replaced.
pub(super) fn read_lossy<R: BufRead>(mut reader: R) -> io::Result<String> {
    let mut bytes = Vec::new();
    reader.read_to_end(&mut bytes)?;
    Ok(String::from_utf8(bytes)
        .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()))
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
