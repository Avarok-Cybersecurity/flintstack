use std::io::{self, BufRead, Write};

use log::warn;

use super::text::{read_lossy, Path};
use super::Collapse;
use crate::util::count::Stacks;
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
        let mut stacks = Stacks::default();
        let mut path = Path::default();
        let mut calls: Vec<usize> = Vec::new();
        for line in lines.filter(|line| !line.trim().is_empty()) {
            let line = line.strip_suffix('\n').unwrap_or(line);
            let line = line.strip_suffix('\r').unwrap_or(line);
            let (level, name, own) = parse(line)?;
            // The program at level 0 is not a caller of the functions at level 1.
            let level = level.saturating_sub(1);
            if level > path.len() {
                return Err(invalid(format!("Skipped indentation level at line:\n{line}")));
            }
            while path.len() > level {
                end_stack(&mut stacks, &path, calls.pop());
                path.pop();
            }
            path.set(level, name);
            calls.push(own);
        }
        // The callers of the last row are not written, as in the original.
        end_stack(&mut stacks, &path, calls.pop());
        stacks.write(writer)
    }

    fn is_applicable(&mut self, input: &str) -> Option<bool> {
        input.lines().next().map(is_header)
    }
}

fn end_stack(stacks: &mut Stacks, path: &Path, calls: Option<usize>) {
    if let Some(calls) = calls.filter(|calls| *calls > 0) {
        stacks.set(path.as_str().to_string(), calls);
    }
}

fn is_header(line: &str) -> bool {
    line.strip_prefix('\u{feff}').unwrap_or(line).trim() == HEADER
}

/// Level, function name and number of calls.
fn parse(line: &str) -> io::Result<(usize, &str, usize)> {
    let no_name = || invalid(format!("Unable to parse function name from line:\n{line}"));
    let (level, rest) = match line.strip_prefix('"') {
        Some(quoted) => quoted.split_once("\",").ok_or_else(no_name)?,
        None => line.split_once(',').ok_or_else(no_name)?,
    };
    let (name, rest) =
        rest.strip_prefix('"').and_then(|r| r.split_once('"')).ok_or_else(no_name)?;
    let rest = rest.strip_prefix(',').unwrap_or(rest);
    let calls = match rest.strip_prefix('"') {
        Some(quoted) => quoted.split('"').next(),
        None => rest.split(',').next(),
    };
    Ok((integer(level)?, name, integer(calls.unwrap_or_default())?))
}

/// A number with a separator between every three digits; nothing is 0.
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
    if number.is_empty() {
        return Ok(0);
    }
    number.parse().map_err(|_| unparsable(text))
}

fn unparsable(text: &str) -> io::Error {
    invalid(format!("Unable to parse integer from '{text}'"))
}
