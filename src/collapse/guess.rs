use std::io::{self, BufRead, Read, Write};

use log::{error, info};

use super::{default_threads, dtrace, ghcprof, perf, sample, vsprof, vtune, xctrace, Collapse};
use crate::util::not_utf8;

/// How to fold a profile of unknown format.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Options {
    /// How many threads work, for the formats that can use several; 0 counts as 1.
    pub nthreads: usize,
}

impl Default for Options {
    fn default() -> Self {
        Self { nthreads: default_threads() }
    }
}

/// Finds the format of a profile and folds it.
#[derive(Clone, Default)]
pub struct Folder {
    opt: Options,
}

impl From<Options> for Folder {
    fn from(opt: Options) -> Self {
        Self { opt }
    }
}

#[derive(Clone, Copy)]
enum Format {
    Perf,
    Dtrace,
    Sample,
    Vtune,
    Vsprof,
    Xctrace,
    Ghcprof,
}

/// In this order each format is asked.
const FORMATS: [(&str, Format); 7] = [
    ("perf", Format::Perf),
    ("dtrace", Format::Dtrace),
    ("sample", Format::Sample),
    ("vtune", Format::Vtune),
    ("vsprof", Format::Vsprof),
    ("ghcprof", Format::Ghcprof),
    ("xctrace", Format::Xctrace),
];

/// Runs `$do` with the folder of a format; the trait cannot be used as an object.
macro_rules! with_folder {
    ($format:expr, $threads:expr, |$folder:ident| $do:expr) => {
        match $format {
            Format::Perf => {
                let mut $folder =
                    perf::Folder::from(perf::Options { nthreads: $threads, ..Default::default() });
                $do
            }
            Format::Dtrace => {
                let mut $folder = dtrace::Folder::from(dtrace::Options {
                    nthreads: $threads,
                    ..Default::default()
                });
                $do
            }
            Format::Sample => {
                let mut $folder = sample::Folder::default();
                $do
            }
            Format::Vtune => {
                let mut $folder = vtune::Folder::default();
                $do
            }
            Format::Vsprof => {
                let mut $folder = vsprof::Folder::default();
                $do
            }
            Format::Xctrace => {
                let mut $folder = xctrace::Folder::default();
                $do
            }
            Format::Ghcprof => {
                let mut $folder = ghcprof::Folder::default();
                $do
            }
        }
    };
}

impl Folder {
    fn applicable(&self, format: Format, input: &str) -> Option<bool> {
        with_folder!(format, self.opt.nthreads, |folder| folder.is_applicable(input))
    }

    fn find(&self, input: &str) -> Option<(&'static str, Format)> {
        FORMATS.into_iter().find(|(_, format)| self.applicable(*format, input) == Some(true))
    }
}

/// The first look is at the ten lines the original starts with. Each further look is twice as long,
/// so detection stays linear.
const FIRST_LINES: usize = 10;
const SECOND_LOOK: usize = 1 << 12;

impl Collapse for Folder {
    fn collapse<R, W>(&mut self, mut reader: R, writer: W) -> io::Result<()>
    where
        R: BufRead,
        W: Write,
    {
        let mut start = Vec::new();
        let mut at_end = false;
        for _ in 0..FIRST_LINES {
            at_end = reader.read_until(b'\n', &mut start)? == 0;
        }
        loop {
            let whole_lines = memchr::memrchr(b'\n', &start).map_or(0, |at| at + 1);
            let known = if at_end { start.len() } else { whole_lines };
            let (text, broken) = match std::str::from_utf8(&start[..known]) {
                Ok(text) => (text, false),
                Err(e) => {
                    let valid = std::str::from_utf8(&start[..e.valid_up_to()]).unwrap_or_default();
                    (&valid[..valid.rfind('\n').map_or(0, |at| at + 1)], true)
                }
            };
            if let Some((name, format)) = self.find(text) {
                info!("Using {name} collapser");
                let input = io::Cursor::new(start).chain(reader);
                return with_folder!(format, self.opt.nthreads, |folder| folder
                    .collapse(input, writer));
            }
            if broken {
                return Err(not_utf8());
            }
            if at_end {
                error!("No applicable collapse implementation found for input");
                return Ok(());
            }
            let look = start.len().max(SECOND_LOOK);
            at_end = (&mut reader).take(look as u64).read_to_end(&mut start)? < look;
        }
    }

    fn is_applicable(&mut self, input: &str) -> Option<bool> {
        let answers = FORMATS.map(|(_, format)| self.applicable(format, input));
        if answers.contains(&Some(true)) {
            return Some(true);
        }
        answers.iter().all(|answer| *answer == Some(false)).then_some(false)
    }
}
