use std::io::{self, BufRead, Write};

use log::warn;

use super::text::{read_lossy, Path};
use super::{names, Collapse};
use crate::util::count::{self, Counts};
use crate::util::hash::Seed;
use crate::util::invalid;

/// How to fold the output of `sample`.
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct Options {
    /// Leave out the module in front of each function.
    pub no_modules: bool,
}

/// Folds the output of the macOS program `sample`.
#[derive(Clone, Default)]
pub struct Folder {
    opt: Options,
}

impl From<Options> for Folder {
    fn from(opt: Options) -> Self {
        Self { opt }
    }
}

const START: &str = "Call graph:";
const END: &str = "Total number in stack";

impl Collapse for Folder {
    fn collapse<R, W>(&mut self, reader: R, writer: W) -> io::Result<()>
    where
        R: BufRead,
        W: Write,
    {
        let text = read_lossy(reader)?;
        let mut lines = text.lines();
        if !lines.by_ref().any(|line| line.starts_with(START)) {
            warn!("File ended before start of call graph");
            return Ok(());
        }
        let mut stacks = Counts::new(Seed::random());
        let mut path = Path::default();
        let mut count = 0;
        loop {
            let line =
                lines.next().ok_or_else(|| invalid("File ended before end of call graph"))?;
            if line.starts_with(END) {
                break;
            }
            if line.trim().is_empty() {
                continue;
            }
            let line = line.trim_end();
            let (level, text) = split_level(line)?;
            if level > path.len() {
                return Err(invalid(format!("Skipped indentation level at line:\n{line}")));
            }
            let (samples, frame) = text
                .split_once(' ')
                .ok_or_else(|| invalid(format!("Unable to parse stack line:\n{line}")))?;
            let samples = samples
                .parse()
                .map_err(|_| invalid(format!("Invalid samples field: {samples}")))?;
            // Only a line without children is a stack of its own.
            if path.len() > 0 && level < path.len() {
                end_stack(&mut stacks, &path, count);
            }
            path.set(level, &self.name(frame));
            count = samples;
        }
        end_stack(&mut stacks, &path, count);
        count::write(&[stacks], writer)
    }

    fn is_applicable(&mut self, input: &str) -> Option<bool> {
        let mut started = false;
        for line in input.lines() {
            if line.starts_with(START) {
                started = true;
            } else if line.starts_with(END) {
                return Some(started);
            }
        }
        None
    }
}

/// A stack that ends in one of these waits; it does no work.
const WAITING: [&str; 10] = [
    "__psynch_cvwait",
    "__select",
    "__semwait_signal",
    "__ulock_wait",
    "__wait4",
    "__workq_kernreturn",
    "kevent",
    "mach_msg_trap",
    "read",
    "semaphore_wait_trap",
];

fn end_stack(stacks: &mut Counts<1>, path: &Path, count: usize) {
    if !WAITING.iter().any(|name| path.as_str().ends_with(name)) {
        *stacks.of(path.as_str()) = [count as u64];
    }
}

/// The level and the text after the indentation.
fn split_level(line: &str) -> io::Result<(usize, &str)> {
    let rest = line
        .strip_prefix("    ")
        .ok_or_else(|| invalid(format!("Stack line doesn't start with 4 spaces:\n{line}")))?;
    let text = rest.trim_start_matches([' ', '+', '!', ':', '|']);
    if text.is_empty() {
        return Err(invalid(format!("Found stack line with only indent characters:\n{line}")));
    }
    let indent = rest.len() - text.len();
    if indent % 2 != 0 {
        return Err(invalid(format!("Odd number of indentation characters for line:\n{line}")));
    }
    Ok((indent / 2, text))
}

impl Folder {
    fn name(&self, frame: &str) -> String {
        let function = names::demangle(frame.split('(').next().unwrap_or_default().trim_end());
        let module = frame.rsplit_once("(in ").map_or(frame, |(_, module)| module);
        let module = module.split_once(')').map_or("", |(module, _)| module);
        let module = module.strip_suffix(".dylib").unwrap_or(module);
        if self.opt.no_modules || module.is_empty() {
            return function.into_owned();
        }
        format!("{module}`{function}")
    }
}
