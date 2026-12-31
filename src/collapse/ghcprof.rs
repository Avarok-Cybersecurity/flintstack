use std::io::{self, BufRead, Write};

use log::warn;

use super::text::{read_lossy, Path};
use super::Collapse;
use crate::util::count::{self, Counts};
use crate::util::hash::Seed;
use crate::util::invalid;

/// Which column of the report is counted.
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub enum Source {
    /// Own time in percent, times ten.
    #[default]
    PercentTime,
    /// Own ticks, from a report made with `-P`.
    Ticks,
    /// Own allocated bytes, from a report made with `-P`.
    Bytes,
}

/// How to fold a GHC report.
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct Options {
    /// Which column is counted.
    pub source: Source,
}

/// Folds the cost centre tree of a GHC `.prof` report.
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
        let text = read_lossy(reader)?;
        let mut lines = text.lines();
        let Some(columns) = lines.find_map(Columns::from_header) else {
            warn!("File ended before start of call graph");
            return Ok(());
        };
        columns.check(&self.opt.source)?;
        lines.next();
        let mut stacks = Counts::<1>::new(Seed::random());
        let mut path = Path::default();
        for line in lines.take_while(|line| !line.trim().is_empty()) {
            let (name, module, cost) = columns.row(line, &self.opt.source);
            let level = name.len() - name.trim_start_matches(' ').len();
            if !path.set(
                level,
                &format!("{module}.{}", line.split_whitespace().next().unwrap_or_default()),
            ) {
                return Err(invalid(format!("Skipped indentation level at line:\n{line}")));
            }
            let value: f64 =
                cost.parse().map_err(|_| invalid(format!("Invalid cost field: \"{cost}\"")))?;
            let scale = if matches!(self.opt.source, Source::PercentTime) { 10.0 } else { 1.0 };
            stacks.add(path.as_str(), (value * scale) as u64);
        }
        count::write(&[stacks], writer)
    }

    fn is_applicable(&mut self, input: &str) -> Option<bool> {
        input.lines().any(|line| Columns::from_header(line).is_some()).then_some(true)
    }
}

/// Where the columns begin, in characters.
struct Columns {
    module: usize,
    time: usize,
    ticks: Option<usize>,
    bytes: Option<usize>,
}

impl Columns {
    fn from_header(line: &str) -> Option<Self> {
        const WORDS: [&str; 10] = [
            "COST", "CENTRE", "MODULE", "SRC", "no.", "entries", "%time", "%alloc", "%time",
            "%alloc",
        ];
        let mut starts = [0; WORDS.len()];
        let mut at = 0;
        for (i, (word, start)) in WORDS.iter().zip(&mut starts).enumerate() {
            let rest = &line[at..];
            let gap = rest.len() - rest.trim_start().len();
            if (gap == 0 && i > 0) || !rest[gap..].starts_with(word) {
                return None;
            }
            *start = at + gap;
            at = *start + word.len();
        }
        if line[at..].starts_with(|c: char| !c.is_whitespace()) {
            return None;
        }
        let [_, _, module, _, _, _, time, ..] = starts;
        let inherited = at;
        // A column begins where the text before it ends.
        let column = |word: &str| {
            let found = inherited + line[inherited..].find(word)?;
            Some(line[..found].trim_end().len())
        };
        let (ticks, bytes) = (column("ticks"), column("bytes"));
        Some(Self { module, time, ticks, bytes })
    }

    fn check(&self, source: &Source) -> io::Result<()> {
        let missing = match source {
            Source::Ticks if self.ticks.is_none() => "ticks",
            Source::Bytes if self.bytes.is_none() => "bytes",
            _ => return Ok(()),
        };
        Err(invalid(format!("Expected '{missing}' column but it was not present")))
    }

    /// The text before the module column, the module and the cost.
    fn row<'a>(&self, line: &'a str, source: &Source) -> (&'a str, &'a str, &'a str) {
        let from =
            |column: usize| line.char_indices().nth(column).map_or("", |(at, _)| &line[at..]);
        let word = |column: usize| from(column).split_whitespace().next().unwrap_or_default();
        let cost = match source {
            Source::PercentTime => word(self.time),
            Source::Ticks => self.ticks.map_or("", word),
            Source::Bytes => self.bytes.map_or("", word),
        };
        (&line[..line.len() - from(self.module).len()], word(self.module), cost)
    }
}
