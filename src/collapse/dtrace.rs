use std::io::{self, BufRead, Write};

use log::warn;

use super::parallel::{self, Worker};
use super::stacks::{self, Stacks};
use super::{default_threads, names, Collapse};
use crate::util::hash::Seed;
use crate::util::{invalid, lines, lossy, trim, trim_line};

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
            if std::str::from_utf8(&line).is_ok_and(|line| line.trim().is_empty()) {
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
        let mut in_stack = false;
        for line in lines.filter(|line| !line.is_empty()) {
            if count(line.as_bytes()).is_some() {
                return Some(in_stack);
            }
            in_stack = true;
            let address = |digits| u64::from_str_radix(digits, 16).is_ok();
            if !line.contains('`') && !line.strip_prefix("0x").is_some_and(address) {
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

/// A line that is only a number, which may have a plus sign.
fn count(line: &[u8]) -> Option<u64> {
    if !line.first()?.is_ascii_digit() && line[0] != b'+' {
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
        let text = lossy(block);
        for line in lines(&text).map(trim_line).filter(|line| !line.is_empty()) {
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
        // With offsets, the leaf still loses its own, and all that follows it.
        let cut = self.keep_offsets && self.units.is_empty();
        let end = if self.keep_offsets { None } else { line.rfind('+') };
        let line = &line[..end.unwrap_or(line.len())];
        let (unit, _) = self.stacks.unit(cut.into(), [line.as_bytes(), b""], |out| {
            let name = without_arguments(line);
            let (name, offset) = name.split_at(match self.keep_offsets {
                true => name.rfind('+').unwrap_or(name.len()),
                false => name.len(),
            });
            let frame = match name.split_once('`') {
                Some((module, function)) => {
                    let symbol = function.trim_end();
                    let readable = names::demangle(symbol);
                    format!("{module}`{}", if readable == symbol { function } else { &readable })
                }
                None if line.is_empty() => "-".to_string(),
                None => name.to_string(),
            };
            let start = out.len();
            // The original reads leading `L`s as the mark of a Java class, but only on this path.
            let marked = self.keep_offsets || frame.contains("->");
            names::push_inlined(out, &(frame + offset).replace(';', ":"), |part| {
                if marked { part.trim_start_matches('L') } else { part }.to_string()
            });
            if cut {
                let name = start + out[start..].rfind(';').map_or(0, |at| at + 1);
                out.truncate(out[name..].rfind('+').map_or(out.len(), |at| name + at));
            }
        });
        self.units.push(unit);
    }
}
