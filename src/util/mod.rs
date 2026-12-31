//! Small building blocks shared by the parsers and the SVG writer.

pub(crate) mod count;
pub(crate) mod hash;
pub(crate) mod number;
pub(crate) mod table;

use std::borrow::Cow;
use std::io;

/// The error every malformed input ends in: kind `InvalidData` with a message.
pub(crate) fn invalid<M: Into<String>>(message: M) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

/// The error the standard library gives for text that is not UTF-8.
pub(crate) fn not_utf8() -> io::Error {
    invalid("stream did not contain valid UTF-8")
}

/// `bytes` as text, with what is not UTF-8 replaced. Checking a whole block is much faster than
/// the repair, and nearly always enough.
pub(crate) fn lossy(bytes: &[u8]) -> Cow<'_, str> {
    std::str::from_utf8(bytes).map_or_else(|_| String::from_utf8_lossy(bytes), Cow::Borrowed)
}

/// `bytes` without the white space at its start.
pub(crate) fn trim_start(bytes: &[u8]) -> &[u8] {
    let start = bytes.iter().position(|b| !b.is_ascii_whitespace());
    &bytes[start.unwrap_or(bytes.len())..]
}

/// `bytes` without the white space at its end.
pub(crate) fn trim_end(bytes: &[u8]) -> &[u8] {
    let end = bytes.iter().rposition(|b| !b.is_ascii_whitespace());
    &bytes[..end.map_or(0, |last| last + 1)]
}

pub(crate) fn trim(bytes: &[u8]) -> &[u8] {
    trim_end(trim_start(bytes))
}

/// Length of the longest common prefix.
pub(crate) fn common_prefix(a: &[u8], b: &[u8]) -> usize {
    const WORD: usize = 8;
    let mut at = 0;
    for (x, y) in a.chunks_exact(WORD).zip(b.chunks_exact(WORD)) {
        let diff = word(x) ^ word(y);
        if diff != 0 {
            return at + diff.trailing_zeros() as usize / 8;
        }
        at += WORD;
    }
    at + a[at..].iter().zip(&b[at..]).take_while(|(x, y)| x == y).count()
}

/// Reads up to eight bytes as a little-endian number.
pub(crate) fn word(bytes: &[u8]) -> u64 {
    let mut buffer = [0; 8];
    buffer[..bytes.len()].copy_from_slice(bytes);
    u64::from_le_bytes(buffer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_prefix_at_every_length() {
        let a: Vec<u8> = (0..40).collect();
        for n in 0..=40 {
            assert_eq!(common_prefix(&a, &a[..n]), n);
            if n < 40 {
                let mut b = a.clone();
                b[n] ^= 0x80;
                assert_eq!(common_prefix(&a, &b), n);
            }
        }
    }
}
