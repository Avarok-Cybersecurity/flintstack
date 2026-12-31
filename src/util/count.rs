//! Folded output: stacks with their counts, written in byte order.

use std::collections::BTreeMap;
use std::io::{self, Write};

/// Distinct stacks and their counts.
#[derive(Default)]
pub(crate) struct Stacks(BTreeMap<String, usize>);

impl Stacks {
    pub(crate) fn add(&mut self, stack: String, count: usize) {
        let total = self.0.entry(stack).or_insert(0);
        *total = total.wrapping_add(count);
    }

    /// Replaces an earlier count of the same stack.
    pub(crate) fn set(&mut self, stack: String, count: usize) {
        self.0.insert(stack, count);
    }

    pub(crate) fn write<W: Write>(&self, mut writer: W) -> io::Result<()> {
        let mut out = Vec::new();
        for (stack, count) in &self.0 {
            out.extend_from_slice(stack.as_bytes());
            out.push(b' ');
            super::number::integer(&mut out, *count as u64);
            out.push(b'\n');
            if out.len() >= super::number::FLUSH {
                writer.write_all(&out)?;
                out.clear();
            }
        }
        writer.write_all(&out)?;
        writer.flush()
    }
}

/// `count` parsed as a whole number, optionally with a fraction that is dropped.
/// The second value says whether a non-zero fraction was dropped.
pub(crate) fn parse_count(text: &str) -> Option<(u64, bool)> {
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if whole.is_empty() || !digits(whole) || !digits(fraction) {
        return None;
    }
    Some((whole.parse().ok()?, fraction.bytes().any(|b| b != b'0')))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        assert_eq!(parse_count("12"), Some((12, false)));
        assert_eq!(parse_count("2."), Some((2, false)));
        assert_eq!(parse_count("2.00"), Some((2, false)));
        assert_eq!(parse_count("2.01"), Some((2, true)));
        for bad in ["", ".5", "-1", "+1", "1e3", "1.2.3", "18446744073709551616", "x"] {
            assert_eq!(parse_count(bad), None, "{bad}");
        }
    }
}
