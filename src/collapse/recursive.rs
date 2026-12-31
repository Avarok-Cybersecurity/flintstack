use std::io::{self, BufRead, Write};

use super::parallel::{self, Worker};
use super::text::for_lines;
use super::{default_threads, Collapse};
use crate::util::count::{self, Counts};
use crate::util::hash::Seed;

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
            .map(|_| Reader { stacks: Counts::new(seed), merged: String::new() })
            .collect();
        parallel::run(reader, &mut readers)?;
        let parts: Vec<_> = readers.into_iter().map(|reader| reader.stacks).collect();
        count::write(&parts, writer)
    }

    /// Folded stacks look like many other things, so this never answers yes.
    fn is_applicable(&mut self, _input: &str) -> Option<bool> {
        Some(false)
    }
}

struct Reader {
    stacks: Counts<1>,
    /// A stack without its repeated frames.
    merged: String,
}

impl Worker for Reader {
    fn last_end(block: &[u8]) -> Option<usize> {
        memchr::memrchr(b'\n', block).map(|at| at + 1)
    }

    fn work(&mut self, block: &[u8]) -> io::Result<()> {
        for_lines(block, |line| self.line(line))
    }
}

impl Reader {
    fn line(&mut self, line: &str) -> io::Result<()> {
        let parsed =
            line.rsplit_once(' ').and_then(|(stack, count)| Some((stack, count.parse().ok()?)));
        let (stack, count) = parsed.ok_or(io::ErrorKind::InvalidData)?;
        if has_repeats(stack) {
            self.merged.clear();
            let mut previous = None;
            for frame in stack.split(';') {
                if previous != Some(frame) {
                    if previous.is_some() {
                        self.merged.push(';');
                    }
                    self.merged.push_str(frame);
                }
                previous = Some(frame);
            }
            self.stacks.add(&self.merged, count);
        } else {
            self.stacks.add(stack, count);
        }
        Ok(())
    }
}

/// Whether two neighbours are the same frame.
fn has_repeats(stack: &str) -> bool {
    let stack = stack.as_bytes();
    let (mut previous, mut start) = (None, 0);
    for end in memchr::memchr_iter(b';', stack).chain([stack.len()]) {
        let frame = &stack[start..end];
        if previous == Some(frame) {
            return true;
        }
        (previous, start) = (Some(frame), end + 1);
    }
    false
}
