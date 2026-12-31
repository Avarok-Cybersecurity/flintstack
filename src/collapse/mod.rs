//! Profiler output to folded stacks.
//!
//! Each module reads one format. Make its `Folder`, from its `Options` if it has any, and call
//! [`Collapse::collapse`]:
//!
//! ```
//! use flintstack::collapse::{perf, Collapse};
//!
//! let script = b"app 7 1.0: cycles: \n\t2a main+0x5 (/bin/app)\n\n";
//! let mut folded = Vec::new();
//! perf::Folder::default().collapse(&script[..], &mut folded)?;
//! assert_eq!(folded, b"app;main 1\n");
//! # Ok::<(), std::io::Error>(())
//! ```
//!
//! [`guess`] finds the format by itself.

/// DTrace `ustack()` and `stack()` aggregations.
pub mod dtrace;
/// GHC `.prof` reports.
pub mod ghcprof;
/// Any of the other formats, found by looking at the input.
pub mod guess;
/// The output of `perf script`.
pub mod perf;
/// Folded stacks with direct recursion, which becomes one frame.
pub mod recursive;
/// The macOS program `sample`.
pub mod sample;
/// The call tree summary of the Visual Studio profiler.
pub mod vsprof;
/// The top-down report of Intel VTune as CSV.
pub mod vtune;
/// The `time-profile` table of Xcode Instruments, exported by `xctrace`.
pub mod xctrace;

mod lines;
mod names;
mod parallel;
mod stacks;
mod text;

use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;

/// A profiler format that can be folded.
pub trait Collapse {
    /// Reads the profile and writes one `root;caller;leaf count` line per distinct stack.
    fn collapse<R, W>(&mut self, reader: R, writer: W) -> io::Result<()>
    where
        R: BufRead,
        W: Write;

    /// Whether the input, or the beginning of one, is in this format. `None`: not enough to tell.
    fn is_applicable(&mut self, input: &str) -> Option<bool>;

    /// [`collapse`](Collapse::collapse) for a file, or for standard input with `None`.
    fn collapse_file<P, W>(&mut self, infile: Option<P>, writer: W) -> io::Result<()>
    where
        P: AsRef<Path>,
        W: Write,
    {
        match infile {
            Some(path) => {
                self.collapse(BufReader::with_capacity(BUFFER, File::open(path)?), writer)
            }
            None => self.collapse(io::stdin().lock(), writer),
        }
    }

    /// [`collapse_file`](Collapse::collapse_file) to standard output.
    fn collapse_file_to_stdout<P>(&mut self, infile: Option<P>) -> io::Result<()>
    where
        P: AsRef<Path>,
    {
        self.collapse_file(infile, io::stdout().lock())
    }
}

const BUFFER: usize = 1 << 17;

/// The default of every `nthreads`.
fn default_threads() -> usize {
    if cfg!(feature = "multithreaded") {
        std::thread::available_parallelism().map_or(1, usize::from)
    } else {
        1
    }
}
