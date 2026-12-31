//! The line that starts a sample: `my prog 100/101 [000] 10.000001:  250000 cycles:u: `

use crate::util::{trim, trim_end};

/// The parts of an event line.
#[derive(Debug, PartialEq)]
pub(super) struct Event<'a> {
    /// The process name with its spaces.
    pub(super) command: &'a [u8],
    /// `pid/tid`, or only the thread.
    pub(super) numbers: &'a [u8],
    pub(super) name: Option<&'a [u8]>,
    pub(super) period: u64,
    /// A frame on the same line; the sample then has no other.
    pub(super) frame: &'a [u8],
}

pub(super) fn parse(line: &[u8]) -> Option<Event<'_>> {
    let (command, numbers, rest) = split_numbers(trim_end(line))?;
    let mut event = Event { command, numbers, name: None, period: 1, frame: &[] };
    let Some(after_time) = after_colon(rest) else { return Some(event) };
    let (label, rest) = match memchr::memchr(b':', after_time) {
        Some(at) => (&after_time[..at], &after_time[at + 1..]),
        None => (after_time, &b""[..]),
    };
    let name_start = memchr::memrchr(b' ', label).map_or(0, |at| at + 1);
    event.name = Some(&label[name_start..]);
    event.period = period(&label[..name_start]).unwrap_or(1);
    // At the very end of the line `:u` is no modifier.
    let modifier = rest.iter().position(|b| b" :".contains(b)).unwrap_or(0);
    let rest = &rest[modifier..];
    event.frame = trim(rest.strip_prefix(b":").unwrap_or(rest));
    Some(event)
}

/// Finds the first word of digits and slashes that has a word before and after it, or at least a
/// space: the process name may be empty.
fn split_numbers(line: &[u8]) -> Option<(&[u8], &[u8], &[u8])> {
    let mut spaces = memchr::memchr_iter(b' ', line);
    let mut space = spaces.next()?;
    for next in spaces {
        let word = &line[space + 1..next];
        if is_numbers(word) {
            let command = &line[..space];
            return Some((trim(command), word, &line[next..]));
        }
        space = next;
    }
    None
}

fn is_numbers(word: &[u8]) -> bool {
    !word.is_empty() && word.iter().all(|b| b.is_ascii_digit() || *b == b'/')
}

fn after_colon(text: &[u8]) -> Option<&[u8]> {
    memchr::memchr(b':', text).map(|at| &text[at + 1..])
}

/// The whole number that stands one space before the event name.
fn period(before_name: &[u8]) -> Option<u64> {
    let text = before_name.strip_suffix(b" ")?;
    let start = memchr::memrchr(b' ', text).map_or(0, |at| at + 1);
    let digits = &text[start..];
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(digits).ok()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name_and_period(line: &str) -> (Option<&str>, u64) {
        let event = parse(line.as_bytes()).unwrap();
        (event.name.map(|n| std::str::from_utf8(n).unwrap()), event.period)
    }

    #[test]
    fn full_line() {
        let event = parse(b"my prog 100/101 [000] 10.000001:     250000 cycles:u: ").unwrap();
        let want = Event {
            command: b"my prog",
            numbers: b"100/101",
            name: Some(b"cycles"),
            period: 250000,
            frame: b"",
        };
        assert_eq!(event, want);
    }

    #[test]
    fn variations() {
        assert_eq!(name_and_period("a 1 1.0: cycles: "), (Some("cycles"), 1));
        assert_eq!(name_and_period("a 1 1.0:"), (Some(""), 1));
        assert_eq!(name_and_period("a 1 x"), (None, 1));
        assert_eq!(parse(b"a 1 1.0: 5 cycles: fe y (m)").unwrap().frame, b"fe y (m)");
        assert_eq!(parse(b"not an event"), None);
        assert_eq!(parse(b"a 12x 3"), None);
    }
}
