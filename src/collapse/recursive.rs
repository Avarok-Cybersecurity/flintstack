use std::io::{self, BufRead, Write};

use super::parallel::{self, Worker};
use super::stacks::{self, Stacks};
use super::{default_threads, Collapse};
use crate::util::hash::Seed;
use crate::util::not_utf8;

/// How to merge recursion.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Options {
    /// How many threads work; 0 counts as 1.
    pub nthreads: usize,
}

impl Default for Options {
    fn default() -> Self {
        Self { nthreads: default_threads() }
    }
}

/// Reads folded stacks and turns a function that calls itself into one frame.
#[derive(Clone, Default)]
pub struct Folder {
    opt: Options,
}

impl From<Options> for Folder {
    fn from(opt: Options) -> Self {
        Self { opt }
    }
}

impl Collapse for Folder {
    fn collapse<R, W>(&mut self, reader: R, writer: W) -> io::Result<()>
    where
        R: BufRead,
        W: Write,
    {
        let seed = Seed::random();
        let mut readers: Vec<Reader> = (0..self.opt.nthreads.max(1))
            .map(|_| Reader { stacks: Stacks::new(seed), units: Vec::new() })
            .collect();
        parallel::run(reader, &mut readers)?;
        let parts: Vec<_> = readers.into_iter().map(|reader| reader.stacks).collect();
        stacks::write(&parts, writer)
    }

    /// Folded stacks look like many other things, so this never answers yes.
    fn is_applicable(&mut self, _input: &str) -> Option<bool> {
        Some(false)
    }
}

struct Reader {
    stacks: Stacks,
    units: Vec<u32>,
}

impl Worker for Reader {
    fn last_end(block: &[u8]) -> Option<usize> {
        memchr::memrchr(b'\n', block).map(|at| at + 1)
    }

    fn work(&mut self, block: &[u8]) -> io::Result<()> {
        let text = std::str::from_utf8(block).map_err(|_| not_utf8())?;
        text.lines().try_for_each(|line| self.line(line))
    }
}

impl Reader {
    fn line(&mut self, line: &str) -> io::Result<()> {
        let parsed =
            line.rsplit_once(' ').and_then(|(stack, count)| Some((stack, count.parse().ok()?)));
        let (stack, count) = parsed.ok_or(io::ErrorKind::InvalidData)?;
        self.units.clear();
        for frame in stack.rsplit(';') {
            let (unit, _) = self.stacks.unit(0, [frame.as_bytes(), b""], |out| out.push_str(frame));
            if self.units.last() != Some(&unit) {
                self.units.push(unit);
            }
        }
        self.stacks.add(&self.units, count);
        Ok(())
    }
}
