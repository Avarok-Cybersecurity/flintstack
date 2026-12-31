use std::io::{self, BufRead, Write};

use log::warn;

use super::text::{read_lossy, Path};
use super::Collapse;
use crate::util::count::{self, Counts};
use crate::util::hash::Seed;
use crate::util::invalid;

/// Folds the call tree summary of the Visual Studio profiler, exported as CSV. The counts are
/// numbers of calls, not times.
#[derive(Default)]
pub struct Folder(());

const HEADER: &str = "Level,Function Name,Number of Calls,Elapsed Inclusive Time %,\
Elapsed Exclusive Time %,Avg Elapsed Inclusive Time,Avg Elapsed Exclusive Time,Module Name,";

impl Collapse for Folder {
    fn collapse<R, W>(&mut self, reader: R, writer: W) -> io::Result<()>
    where
        R: BufRead,
        W: Write,
    {
        let text = read_lossy(reader)?;
        let mut lines = text.split_inclusive('\n');
        let Some(first) = lines.next() else {
            warn!("File ended before start of call graph");
            return Ok(());
        };
        if !is_header(first) {
            return Err(invalid(format!(
                "Expected first line to be header line\n    {HEADER}\nbut instead got\n    {first}"
            )));
        }
        let mut stacks = Counts::new(Seed::random());
        let mut path = Path::default();
        let mut calls: Vec<usize> = Vec::new();
        for line in lines.filter(|line| !line.trim().is_empty()) {
            let line = line.trim_end();
            let (level, name, own) = parse(line)?;
            // The program at level 0 is not a caller of the functions at level 1.
            let level = level.saturating_sub(1);
            if level > path.len() {
                return Err(invalid(format!("Skipped indentation level at line:\n{line}")));
            }
            end_rows(&mut stacks, &mut path, &mut calls, level);
            path.set(level, name);
            calls.push(own);
        }
        // The callers of the last row are not written, as in the original.
        end_stack(&mut stacks, &path, calls.pop().unwrap_or(0));
        count::write(&[stacks], writer)
    }

    fn is_applicable(&mut self, input: &str) -> Option<bool> {
        input.lines().next().map(is_header)
    }
}

/// Ends the rows from `level` on. If the tree goes back up, each caller loses the calls of the last
/// row below it, unless it has fewer, and is left out if it has as many before or after that; all
/// as in the original.
fn end_rows(stacks: &mut Counts<1>, path: &mut Path, calls: &mut Vec<usize>, level: usize) {
    let goes_up = path.len() > level + 1;
    let mut below = 0;
    while path.len() > level {
        let all = calls.pop().unwrap_or(0);
        if all != below {
            let own = if goes_up { all.checked_sub(below).unwrap_or(all) } else { all };
            if own != below {
                end_stack(stacks, path, own);
            }
            below = own;
        }
        path.pop();
    }
    if let Some(caller) = calls.last_mut().filter(|caller| goes_up && **caller > below) {
        *caller -= below;
    }
}

fn end_stack(stacks: &mut Counts<1>, path: &Path, calls: usize) {
    if calls > 0 {
        *stacks.of(path.as_str()) = [calls as u64];
    }
}

fn is_header(line: &str) -> bool {
    line.trim_start().trim_start_matches('\u{feff}').starts_with(HEADER)
}

/// Level, function name and number of calls.
fn parse(line: &str) -> io::Result<(usize, &str, usize)> {
    let no_name = || invalid(format!("Unable to parse function name from line:\n{line}"));
    if line.split_once(',').map_or(true, |(_, rest)| rest.is_empty()) {
        return Err(invalid(format!("Missing function name in line:\n{line}")));
    }
    let (level, rest) = match line.strip_prefix('"') {
        Some(quoted) => {
            let (level, rest) = quoted.split_once('"').ok_or_else(no_name)?;
            (level, rest.strip_prefix(',').unwrap_or(rest))
        }
        None => line.split_once(',').filter(|(level, _)| !level.is_empty()).ok_or_else(no_name)?,
    };
    let (name, rest) =
        rest.strip_prefix('"').and_then(|r| r.split_once('"')).ok_or_else(no_name)?;
    let rest = rest.strip_prefix(',').unwrap_or(rest);
    let calls = match rest.strip_prefix('"') {
        Some(quoted) => Some(quoted.split_once('"').ok_or_else(|| unparsable(rest))?.0),
        None => rest.split(',').next(),
    };
    Ok((integer(level)?, name, integer(calls.unwrap_or_default())?))
}

/// A number with the same separator between every three digits; nothing is 0.
fn integer(text: &str) -> io::Result<usize> {
    let mut number = String::new();
    let mut groups = text.split([' ', ',', '.']).peekable();
    let mut first = true;
    while let Some(group) = groups.next() {
        let digits = group.bytes().take_while(u8::is_ascii_digit).count();
        let inner = !first && groups.peek().is_some();
        if digits > 3 || (inner && digits == group.len() && digits != 3) {
            return Err(invalid(format!("Missing thousands separator in number '{text}'")));
        }
        if digits < group.len() {
            return Err(unparsable(text));
        }
        number.push_str(group);
        first = false;
    }
    let separator = [' ', ',', '.'];
    let open = text.starts_with(separator) || text.ends_with(separator);
    if open && text.matches(separator).count() > 1 {
        return Err(unparsable(text));
    }
    let mut separators = text.matches(separator);
    let first = separators.next();
    if separators.any(|other| Some(other) != first) {
        return Err(unparsable(text));
    }
    if number.is_empty() {
        return Ok(0);
    }
    number.parse().map_err(|_| unparsable(text))
}

fn unparsable(text: &str) -> io::Error {
    invalid(format!("Unable to parse integer from '{text}'"))
}
