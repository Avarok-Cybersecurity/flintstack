use std::io::{self, BufRead, Write};

use log::warn;

use super::parallel::{self, Worker};
use super::stacks::{self, Stacks};
use super::{default_threads, names, Collapse};
use crate::util::hash::Seed;
use crate::util::{invalid, not_utf8, trim};

/// How to fold DTrace output.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Options {
    /// Keep the offset of every function but the leaf.
    pub includeoffset: bool,
    /// How many threads work; 0 counts as 1.
    pub nthreads: usize,
}

impl Default for Options {
    fn default() -> Self {
        Self { includeoffset: false, nthreads: default_threads() }
    }
}

/// Folds DTrace `ustack()` and `stack()` aggregations.
#[derive(Default)]
pub struct Folder {
    opt: Options,
}

impl From<Options> for Folder {
    fn from(opt: Options) -> Self {
        Self { opt }
    }
}

impl Collapse for Folder {
    fn collapse<R, W>(&mut self, mut reader: R, writer: W) -> io::Result<()>
    where
        R: BufRead,
        W: Write,
    {
        let mut line = Vec::new();
        loop {
            line.clear();
            if reader.read_until(b'\n', &mut line)? == 0 {
                warn!("File ended while skipping headers");
                return Ok(());
            }
            if std::str::from_utf8(&line).map_err(|_| not_utf8())?.trim().is_empty() {
                break;
            }
        }
        let seed = Seed::random();
        let mut readers: Vec<Reader> = (0..self.opt.nthreads.max(1))
            .map(|_| Reader {
                keep_offsets: self.opt.includeoffset,
                stacks: Stacks::new(seed),
                units: Vec::new(),
            })
            .collect();
        parallel::run(reader, &mut readers)?;
        if readers.iter().any(|reader| !reader.units.is_empty()) {
            return Err(invalid("Input data ends in the middle of a stack."));
        }
        let parts: Vec<_> = readers.into_iter().map(|reader| reader.stacks).collect();
        stacks::write(&parts, writer)
    }

    fn is_applicable(&mut self, input: &str) -> Option<bool> {
        let mut lines = input.lines().map(str::trim).skip_while(|line| !line.is_empty());
        lines.next()?;
        for line in lines.filter(|line| !line.is_empty()) {
            if count(line.as_bytes()).is_some() {
                return Some(true);
            }
            if !line.contains('`') && !line.starts_with("0x") {
                return Some(false);
            }
        }
        None
    }
}

struct Reader {
    keep_offsets: bool,
    stacks: Stacks,
    /// The units of the current stack, leaf first.
    units: Vec<u32>,
}

/// Cuts a C++ or Rust path at the last bracket after a `::`. Plain C functions keep theirs.
fn without_arguments(frame: &str) -> &str {
    let bracket =
        frame.find("::").and_then(|path| Some(path + 2 + frame[path + 2..].rfind(['(', '<'])?));
    &frame[..bracket.unwrap_or(frame.len())]
}

/// A line that is only a number.
fn count(line: &[u8]) -> Option<u64> {
    if !line.first()?.is_ascii_digit() || !line.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(line).ok()?.parse().ok()
}

impl Worker for Reader {
    /// Stacks end at a line with a number.
    fn last_end(block: &[u8]) -> Option<usize> {
        let mut end = memchr::memrchr(b'\n', block)?;
        loop {
            let previous = memchr::memrchr(b'\n', &block[..end])?;
            if count(trim(&block[previous + 1..end])).is_some() {
                return Some(end + 1);
            }
            end = previous;
        }
    }

    fn work(&mut self, block: &[u8]) -> io::Result<()> {
        let text = std::str::from_utf8(block).map_err(|_| not_utf8())?;
        for line in text.split('\n').map(str::trim).filter(|line| !line.is_empty()) {
            if let Some(count) = count(line.as_bytes()) {
                self.stacks.add(&self.units, count);
                self.units.clear();
            } else {
                self.add_frame(line);
            }
        }
        Ok(())
    }
}

impl Reader {
    fn add_frame(&mut self, line: &str) {
        let keep = self.keep_offsets && !self.units.is_empty();
        let end = line.rfind('+').filter(|_| !keep).unwrap_or(line.len());
        let frame = without_arguments(&line[..end]);
        let (unit, _) = self.stacks.unit(0, [frame.as_bytes(), b""], |out| {
            names::push_inlined(out, frame, |part| match part.split_once('`') {
                Some((module, function)) => {
                    format!("{module}`{}", names::demangle(function).replace(';', ":"))
                }
                None => part.to_string(),
            });
        });
        self.units.push(unit);
    }
}
