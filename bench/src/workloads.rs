//! What is measured. Every input is generated from a fixed seed.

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
