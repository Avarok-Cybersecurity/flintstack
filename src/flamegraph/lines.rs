//! Folded lines: parsing, ordering and base functions.

use std::io;

use log::warn;

use super::Options;
use crate::util::count::parse_count;
use crate::util::invalid;

/// One usable input line.
#[derive(Clone, Copy, Debug)]
pub(super) struct Line<'a> {
    /// The whole trimmed line: the sort key.
    text: &'a str,
    /// The frames, separated by `;`.
    pub(super) stack: &'a str,
    pub(super) count: u64,
    /// After minus before, for lines with two counts.
    pub(super) delta: Option<i64>,
}

const FRACTIONS: &str = "The input data has fractional sample counts that will be truncated to \
integers. If you need to retain the extra precision you can scale up the sample data and use the \
--factor option to scale it back down.";

/// Parses every line and puts the usable ones in the order the options ask for.
pub(super) fn read<'a, I>(opt: &Options<'_>, input: I) -> io::Result<Vec<Line<'a>>>
where
    I: IntoIterator<Item = &'a str>,
{
    let keeps_order = opt.no_sort && !opt.reverse_stack_order && !opt.flame_chart;
    let mut lines = Vec::new();
    let (mut ignored, mut fractional) = (0_usize, false);
    let mut previous = "";
    let base = if in_default_order(opt) { &opt.base[..] } else { &[] };
    for raw in input {
        let mut text = raw.trim();
        if text.is_empty() || text.starts_with("# ") {
            continue;
        }
        if !base.is_empty() {
            let Some(start) = base_start(base, text) else { continue };
            text = &text[start..];
        }
        let was_fractional = fractional;
        let parsed = parse(text, &mut fractional);
        if keeps_order {
            if text < previous {
                return Err(invalid("unsorted input lines detected"));
            }
            previous = parsed.as_ref().map_or(previous, |line| line.stack);
        }
        if fractional && !was_fractional {
            warn!("{FRACTIONS}");
        }
        match parsed {
            Some(line) => lines.push(line),
            None => ignored += 1,
        }
    }
    if ignored > 0 {
        warn!("Ignored {ignored} lines with invalid format");
    }
    Ok(lines)
}

/// The default order, or the reversed one of a flame chart.
pub(super) fn order(opt: &Options<'_>, lines: &mut [Line<'_>]) {
    if opt.flame_chart {
        lines.reverse();
    } else if !opt.no_sort {
        sort(lines);
    }
}

/// Sorts by the bytes of the whole line. Input from a collapser is sorted already.
pub(super) fn sort(lines: &mut [Line<'_>]) {
    if !lines.windows(2).all(|pair| pair[0].text <= pair[1].text) {
        lines.sort_unstable_by(|a, b| a.text.cmp(b.text));
    }
}

fn in_default_order(opt: &Options<'_>) -> bool {
    !(opt.no_sort || opt.reverse_stack_order || opt.flame_chart)
}

/// Where the deepest base function begins. The first frame does not count, and the last one only in
/// a line without a count.
fn base_start(base: &[String], line: &str) -> Option<usize> {
    let mut end = line.len();
    while let Some(semicolon) = line[..end].rfind(';') {
        if base.iter().any(|name| *name == line[semicolon + 1..end]) {
            return Some(semicolon + 1);
        }
        end = semicolon;
    }
    None
}

/// The text of the lines with the frames of each stack in reverse, one after the other.
pub(super) fn reversed_text(lines: &[Line<'_>]) -> String {
    let mut text = String::with_capacity(lines.iter().map(|l| l.text.len()).sum());
    for line in lines {
        for (i, frame) in line.stack.rsplit(';').enumerate() {
            if i > 0 {
                text.push(';');
            }
            text.push_str(frame);
        }
        text.push_str(&line.text[line.stack.len()..]);
    }
    text
}

/// The same lines over their reversed text, whose parts have the same lengths. The space that a
/// frame had at its outer end is trimmed again, as it is for every stack.
pub(super) fn over_text<'a>(text: &'a str, lines: &[Line<'_>]) -> Vec<Line<'a>> {
    let mut rest = text;
    let moved = lines.iter().map(|line| {
        let (text, after) = rest.split_at(line.text.len());
        rest = after;
        let stack = text[..line.stack.len()].trim();
        Line { text: text.trim_start(), stack, count: line.count, delta: line.delta }
    });
    moved.collect()
}

/// Splits `stack [before] after`. Sets `cut` if a fraction was cut off.
fn parse<'a>(text: &'a str, cut: &mut bool) -> Option<Line<'a>> {
    let (rest, count) = last_count(text, cut)?;
    let line = |stack, delta| Line { text, stack, count, delta };
    Some(match last_count(rest, cut) {
        Some((stack, before)) => line(stack, Some(count.wrapping_sub(before) as i64)),
        None => line(rest, None),
    })
}

fn last_count<'a>(text: &'a str, cut: &mut bool) -> Option<(&'a str, u64)> {
    let space = memchr::memrchr(b' ', text.as_bytes())?;
    let count = parse_count(&text[space + 1..], cut)?;
    Some((text[..space].trim_end(), count))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(text: &str) -> Option<(&str, u64, Option<i64>)> {
        parse(text, &mut false).map(|l| (l.stack, l.count, l.delta))
    }

    #[test]
    fn one_and_two_counts() {
        assert_eq!(parsed("a;b c 3"), Some(("a;b c", 3, None)));
        assert_eq!(parsed("a;b 10 4.5"), Some(("a;b", 4, Some(-6))));
        assert_eq!(parsed("#x 3"), Some(("#x", 3, None)));
        for bad in ["#", "a", "a;b x", "a -1", "a\t3", "a .5"] {
            assert_eq!(parsed(bad), None, "{bad}");
        }
    }

    #[test]
    fn base_functions() {
        let base = ["main".to_string()];
        let cut = |stack: &'static str| base_start(&base, stack).map(|at| &stack[at..]);
        assert_eq!(cut("x;main;p;q"), Some("main;p;q"));
        assert_eq!(cut("x;main;main;q"), Some("main;q"));
        assert_eq!(cut("main;p"), None);
        assert_eq!(cut("x;main 4"), None);
        assert_eq!(cut("x;main"), Some("main"));
        assert_eq!(cut("main"), None);
    }
}
