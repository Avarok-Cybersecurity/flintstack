use std::io::{self, BufRead, Write};

use log::warn;

use super::text::{read_lossy, Path};
use super::Collapse;
use crate::util::count::Stacks;
use crate::util::invalid;

/// How to fold a VTune report.
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct Options {
    /// Leave out the module in front of each function.
    pub no_modules: bool,
}

/// Folds the top-down report of Intel VTune, exported as CSV with the columns function stack, own
/// CPU time and module.
#[derive(Clone, Default)]
pub struct Folder {
    opt: Options,
}

impl From<Options> for Folder {
    fn from(opt: Options) -> Self {
        Self { opt }
    }
}

const HEADER: &str = "Function Stack,CPU Time:Self,Module";

impl Collapse for Folder {
    fn collapse<R, W>(&mut self, reader: R, writer: W) -> io::Result<()>
    where
        R: BufRead,
        W: Write,
    {
        let text = read_lossy(reader)?;
        let mut lines = text.lines();
        if !lines.by_ref().any(|line| line.starts_with(HEADER)) {
            warn!("File ended before header");
            return Ok(());
        }
        let mut stacks = Stacks::default();
        let mut path = Path::default();
        for line in lines.filter(|line| !line.trim().is_empty()) {
            let (function, seconds, module) = parse(line)
                .ok_or_else(|| invalid(format!("Unable to parse stack line:\n{line}")))?;
            let level = line.len() - line.trim_start_matches(' ').len();
            let frame = if self.opt.no_modules || module.is_empty() {
                function.to_string()
            } else {
                format!("{module}`{function}")
            };
            if !path.set(level, &frame) {
                return Err(invalid(format!("Skipped indentation level at line:\n{line}")));
            }
            let seconds: f64 = seconds
                .parse()
                .map_err(|_| invalid(format!("Invalid `CPU Time:Self` field: {seconds}")))?;
            let count = (seconds * 1000.0).round() as usize;
            if count > 0 {
                stacks.set(path.as_str().to_string(), count);
            }
        }
        stacks.write(writer)
    }

    fn is_applicable(&mut self, input: &str) -> Option<bool> {
        input.lines().any(|line| line.starts_with(HEADER)).then_some(true)
    }
}

/// Function, own time and module. A function in quotes may hold commas.
fn parse(line: &str) -> Option<(&str, &str, &str)> {
    let line = line.trim_start_matches(' ');
    let (function, rest) = match line.strip_prefix('"') {
        Some(quoted) => quoted.split_once("\",")?,
        None => line.split_once(',')?,
    };
    let (seconds, module) = rest.split_once(',')?;
    Some((function, seconds, module))
}
