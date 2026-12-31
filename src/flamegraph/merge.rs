//! Lays the stacks side by side and merges equal neighbours into frames.

use super::lines::Line;
use crate::util::common_prefix;

/// A rectangle of the graph.
#[derive(Debug, PartialEq)]
pub(super) struct Frame<'a> {
    /// The full name; empty for the row `all`.
    pub(super) name: &'a str,
    pub(super) depth: usize,
    pub(super) start: u64,
    pub(super) width: u64,
    pub(super) delta: Option<i64>,
}

/// The frames that are wide enough to be drawn, in the order in which they end.
#[derive(Debug)]
pub(super) struct Frames<'a> {
    pub(super) list: Vec<Frame<'a>>,
    pub(super) total: u64,
    /// Rows down to the deepest frame in `list`, and at least the root's.
    pub(super) rows: usize,
    pub(super) max_delta: u64,
}

/// A frame that has not ended.
struct Open {
    name_start: usize,
    /// Where its name ends in the current stack.
    name_end: usize,
    start: u64,
    delta: Option<i64>,
}

/// Merges `lines`, dropping frames narrower than `min_width` percent.
pub(super) fn merge<'a>(lines: &[Line<'a>], min_width: f64) -> Frames<'a> {
    let total = lines.iter().fold(0_u64, |sum, line| sum.wrapping_add(line.count));
    let max_delta = lines.iter().filter_map(|l| l.delta).map(i64::unsigned_abs).max();
    let mut frames =
        Frames { list: Vec::new(), total, rows: 1, max_delta: max_delta.unwrap_or(0).max(1) };

    let root_delta = lines.first().and_then(|line| line.delta).map(|_| 0);
    let mut open: Vec<Open> = Vec::new();
    let mut previous = "";
    let mut now = 0_u64;
    for line in lines {
        let stack = line.stack;
        let shared = shared_frames(&open, previous, stack);
        frames.close(&open[shared..], shared, previous, now, min_width);
        open.truncate(shared);

        let mut from = open.last().map_or(0, |frame| frame.name_end + 1);
        while from <= stack.len() {
            let end =
                memchr::memchr(b';', &stack.as_bytes()[from..]).map_or(stack.len(), |n| from + n);
            let delta = line.delta.map(|d| if end == stack.len() { d } else { 0 });
            open.push(Open { name_start: from, name_end: end, start: now, delta });
            from = end + 1;
        }
        previous = stack;
        now = now.wrapping_add(line.count);
    }
    frames.push("", 0, 0, now, root_delta, min_width);
    frames.close(&open, 0, previous, now, min_width);
    frames
}

/// How many of the open frames the next stack continues.
fn shared_frames(open: &[Open], previous: &str, stack: &str) -> usize {
    let same = common_prefix(previous.as_bytes(), stack.as_bytes());
    let ends_here = same == stack.len() || stack.as_bytes()[same] == b';';
    open.partition_point(|frame| frame.name_end < same || (frame.name_end == same && ends_here))
}

impl<'a> Frames<'a> {
    /// Ends `open`, whose first frame is number `first` of its stack.
    fn close(&mut self, open: &[Open], first: usize, stack: &'a str, now: u64, min_width: f64) {
        for (i, frame) in open.iter().enumerate() {
            let name = &stack[frame.name_start..frame.name_end];
            let width = now.wrapping_sub(frame.start);
            self.push(name, first + i + 1, frame.start, width, frame.delta, min_width);
        }
    }

    fn push(
        &mut self,
        name: &'a str,
        depth: usize,
        start: u64,
        width: u64,
        delta: Option<i64>,
        min_width: f64,
    ) {
        // Computed like this it drops the same frames as the original at the limit.
        if (width as f64) < min_width / (100.0 / self.total as f64) {
            return;
        }
        self.rows = self.rows.max(depth + 1);
        self.list.push(Frame { name, depth, start, width, delta });
    }
}

/// `part` of `total` in percent, rounded like the original does.
pub(super) fn percent(part: u64, total: u64) -> f64 {
    part as f64 * (100.0 / total as f64)
}

#[cfg(test)]
mod tests {
    use super::super::{lines, Options};
    use super::*;

    fn frames(text: &str) -> Vec<(String, usize, u64, u64)> {
        let lines = lines::read(&Options::default(), text.lines()).unwrap();
        let merged = merge(&lines, 0.0);
        merged.list.iter().map(|f| (f.name.to_string(), f.depth, f.start, f.width)).collect()
    }

    #[test]
    fn neighbours_merge_and_the_shallowest_ends_first() {
        let want = [("c", 2, 0, 2), ("cd", 2, 2, 3), ("", 0, 0, 9), ("a", 1, 0, 9), ("", 2, 5, 4)];
        let want: Vec<_> = want.iter().map(|&(n, d, s, w)| (n.to_string(), d, s, w)).collect();
        assert_eq!(frames("a;c 2\na;cd 3\na; 4"), want);
    }

    #[test]
    fn a_prefix_stack_opens_nothing() {
        assert_eq!(frames("a;b 1\na 1").len(), 3);
        assert_eq!(frames("a 1\na;b 1").len(), 3);
    }
}
