//! What is measured: inputs generated from a fixed seed, and recordings of real programs.

use flintstack_gen::Workload as Tree;

use crate::library::{ours, theirs, Kind, Output};

pub struct Workload {
    pub name: &'static str,
    /// Whether the number of threads matters.
    pub parallel: bool,
    pub input: fn() -> Vec<String>,
    pub run: fn(Kind, &[String], usize) -> Output,
}

macro_rules! run {
    ($call:ident) => {
        |kind, input, threads| match kind {
            Kind::Flintstack => ours::$call(input, threads),
            Kind::Inferno => theirs::$call(input, threads),
        }
    };
}

/// A program with `symbols` functions and stacks of 20 to 70 frames. Most samples hit the same paths,
/// as in a program with hot loops.
fn tree(seed: u64, symbols: usize) -> Tree {
    Tree::new(seed, symbols, (20, 70), 4)
}

/// The same, but nearly every sample has a stack of its own.
fn wide_tree(seed: u64, symbols: usize) -> Tree {
    Tree::new(seed, symbols, (20, 70), 32)
}

/// The directory that `scripts/bench/record.sh` wrote to.
pub const RECORDINGS: &str = "FLINTSTACK_RECORDINGS";

/// What `perf script` printed for a real program.
fn recording(name: &str) -> Vec<String> {
    let dir = std::env::var(RECORDINGS).expect("FLINTSTACK_RECORDINGS names the recordings");
    let path = std::path::Path::new(&dir).join(format!("{name}.perf"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    vec![String::from_utf8(bytes).expect("a recording in UTF-8")]
}

const fn on(
    name: &'static str,
    parallel: bool,
    input: fn() -> Vec<String>,
    run: fn(Kind, &[String], usize) -> Output,
) -> Workload {
    Workload { name, parallel, input, run }
}

pub const WORKLOADS: &[Workload] = &[
    on("perf", true, || vec![tree(1, 4000).perf_script(20_000)], run!(perf)),
    on("perf-wide", true, || vec![wide_tree(1, 4000).perf_script(20_000)], run!(perf)),
    on("perf-small", true, || vec![tree(1, 400).perf_script(100)], run!(perf)),
    on("perf-to-svg", true, || vec![tree(1, 4000).perf_script(20_000)], run!(whole)),
    on("guess-perf", true, || vec![tree(1, 4000).perf_script(20_000)], run!(guess)),
    on("dtrace", true, || vec![tree(2, 4000).dtrace(20_000)], run!(dtrace)),
    on("recursive", true, || vec![wide_tree(3, 4000).folded(20_000)], run!(recursive)),
    on("xctrace", false, || vec![tree(4, 4000).xctrace(20_000)], run!(xctrace)),
    on("svg", false, || vec![tree(5, 4000).folded(20_000)], run!(svg)),
    on("svg-wide", false, || vec![wide_tree(5, 4000).folded(20_000)], run!(svg)),
    on("svg-small", false, || vec![tree(5, 400).folded(100)], run!(svg)),
    on(
        "diff",
        false,
        || vec![wide_tree(6, 4000).folded(10_000), wide_tree(6, 4000).folded(12_000)],
        run!(diff),
    ),
];

/// Recordings of real programs, folded, and folded and drawn. They exist only where perf ran.
pub const REAL: &[Workload] = &[
    on("real-rustc", true, || recording("rustc"), run!(perf)),
    on("real-git", true, || recording("git"), run!(perf)),
    on("real-python", true, || recording("python"), run!(perf)),
    on("real-sqlite", true, || recording("sqlite"), run!(perf)),
    on("real-machine", true, || recording("machine"), run!(perf)),
    on("real-rustc-to-svg", true, || recording("rustc"), run!(whole)),
    on("real-git-to-svg", true, || recording("git"), run!(whole)),
    on("real-python-to-svg", true, || recording("python"), run!(whole)),
    on("real-sqlite-to-svg", true, || recording("sqlite"), run!(whole)),
    on("real-machine-to-svg", true, || recording("machine"), run!(whole)),
];
