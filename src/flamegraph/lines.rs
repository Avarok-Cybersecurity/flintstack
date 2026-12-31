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
    for raw in input {
        let text = raw.trim();
        if text.is_empty() || text.starts_with("# ") {
            continue;
        }
        let parsed = parse(text);
        if keeps_order {
            let stack = parsed.map_or_else(|| before_last_space(text), |(line, _)| line.stack);
            if stack < previous {
                return Err(invalid("unsorted input lines detected"));
            }
            previous = stack;
        }
        match parsed {
            Some((line, cut)) => {
                fractional |= cut;
                lines.push(line);
            }
            None => ignored += 1,
        }
    }
    if fractional {
        warn!("{FRACTIONS}");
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

/// Keeps the stacks that hold a base function and cuts them to start there.
pub(super) fn cut_to_base(base: &[String], lines: &mut Vec<Line<'_>>) {
    lines.retain_mut(|line| match base_start(base, line.stack) {
        Some(start) => {
            line.stack = &line.stack[start..];
            line.text = &line.text[start..];
            true
        }
        None => false,
    });
}

/// Where the deepest base function begins; the first and the last frame do not count.
fn base_start(base: &[String], stack: &str) -> Option<usize> {
    let mut end = stack.rfind(';')?;
    while let Some(semicolon) = stack[..end].rfind(';') {
        if base.iter().any(|name| *name == stack[semicolon + 1..end]) {
            return Some(semicolon + 1);
        }
        end = semicolon;
    }
    None
}

/// The lines with the frames of each stack in reverse, as text to be parsed again.
pub(super) fn reversed(lines: &[Line<'_>]) -> String {
    let mut text = String::with_capacity(lines.iter().map(|l| l.text.len() + 1).sum());
    for line in lines {
        for (i, frame) in line.stack.rsplit(';').enumerate() {
            if i > 0 {
                text.push(';');
            }
            text.push_str(frame);
        }
        text.push_str(&line.text[line.stack.len()..]);
        text.push('\n');
    }
    text
}

fn before_last_space(text: &str) -> &str {
    text.rsplit_once(' ').map_or(text, |(stack, _)| stack.trim_end())
}

/// Splits `stack [before] after`. The flag says whether a fraction was cut off.
fn parse(text: &str) -> Option<(Line<'_>, bool)> {
    let (rest, (count, cut)) = last_count(text)?;
    let line = |stack, delta| Line { text, stack, count, delta };
    Some(match last_count(rest) {
        Some((stack, (before, cut_before))) => {
            (line(stack, Some(count.wrapping_sub(before) as i64)), cut | cut_before)
        }
        None => (line(rest, None), cut),
    })
}

fn last_count(text: &str) -> Option<(&str, (u64, bool))> {
    let space = memchr::memrchr(b' ', text.as_bytes())?;
    let count = parse_count(&text[space + 1..])?;
    Some((text[..space].trim_end(), count))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(text: &str) -> Option<(&str, u64, Option<i64>)> {
        parse(text).map(|(l, _)| (l.stack, l.count, l.delta))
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
        assert_eq!(cut("x;main"), None);
        assert_eq!(cut("main"), None);
    }
}
