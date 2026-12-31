//! The areas of the library, and the words that mean something in each format.

use crate::words::{FOLDED, GHC, NAMES, PERF, SAMPLE, TABLE, XML};

pub struct Area {
    /// The folder of golden inputs, and the name for `library::call`.
    pub name: &'static str,
    pub words: &'static [&'static str],
}

const fn area(name: &'static str, words: &'static [&'static str]) -> Area {
    Area { name, words }
}

pub const AREAS: &[Area] = &[
    area("flamegraph", FOLDED),
    area("diff", FOLDED),
    area("recursive", FOLDED),
    area("perf", PERF),
    area("dtrace", NAMES),
    area("sample", SAMPLE),
    area("vtune", TABLE),
    area("vsprof", TABLE),
    area("xctrace", XML),
    area("ghcprof", GHC),
    area("guess", PERF),
];
