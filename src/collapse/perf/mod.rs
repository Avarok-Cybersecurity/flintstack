mod event;
mod frame;
mod worker;

use std::io::{self, BufRead, Write};

use super::{default_threads, parallel, stacks, Collapse};
use crate::util::hash::Seed;
use worker::Reader;

/// How to fold the output of `perf script`.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Options {
    /// Mark functions from a just-in-time compiler with `_[j]`.
    pub annotate_jit: bool,
    /// Mark kernel functions with `_[k]`.
    pub annotate_kernel: bool,
    /// Count only this event. `None` takes the first one in the input.
    pub event_filter: Option<String>,
    /// Show the address of functions without a name.
    pub include_addrs: bool,
    /// Add the process number to the process name.
    pub include_pid: bool,
    /// Add the process and thread numbers to the process name.
    pub include_tid: bool,
    /// How many threads work; 0 counts as 1.
    pub nthreads: usize,
    /// Leave out everything that called one of these functions.
    pub skip_after: Vec<String>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            annotate_jit: false,
            annotate_kernel: false,
            event_filter: None,
            include_addrs: false,
            include_pid: false,
            include_tid: false,
            nthreads: default_threads(),
            skip_after: Vec::new(),
        }
    }
}

/// Folds the output of `perf script`.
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
    fn collapse<R, W>(&mut self, reader: R, writer: W) -> io::Result<()>
    where
        R: BufRead,
        W: Write,
    {
        let seed = Seed::random();
        let threads = self.opt.nthreads.max(1);
        let mut readers: Vec<Reader<'_>> =
            (0..threads).map(|_| Reader::new(&self.opt, seed)).collect();
        parallel::run(reader, &mut readers)?;
        let parts: Vec<_> = readers.into_iter().map(Reader::finish).collect();
        stacks::write(&parts, writer)
    }

    fn is_applicable(&mut self, input: &str) -> Option<bool> {
        let mut in_sample = false;
        for line in input.lines().filter(|line| !line.trim_start().starts_with('#')) {
            if line.trim().is_empty() {
                in_sample = false;
            } else if in_sample {
                return Some(frame::parse(line.as_bytes()).is_some());
            } else if event::parse(line.trim().as_bytes()).is_some() {
                in_sample = true;
            } else {
                return Some(false);
            }
        }
        None
    }
}
