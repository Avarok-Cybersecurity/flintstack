//! Seeded, synthetic profiler output. The same seed always gives the same bytes, so a benchmark or
//! a failing comparison can be reproduced anywhere.
#![forbid(unsafe_code)]

mod formats;

use std::fmt::Write;

/// SplitMix64: small, seedable and stable across platforms.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }
}

const MODULES: [&str; 10] = [
    "alloc::vec::Vec<T,A>",
    "core::iter::traits::iterator::Iterator",
    "tokio::runtime::scheduler::multi_thread::worker",
    "hyper::proto::h1::dispatch::Dispatcher<D,Bs,I,T>",
    "serde_json::de::Deserializer<R>",
    "hashbrown::raw::RawTable<T,A>",
    "app::handlers::orders",
    "std::sys::backtrace",
    "regex_automata::meta::regex",
    "parking_lot_core::parking_lot",
];
const FUNCTIONS: [&str; 12] = [
    "poll",
    "next",
    "push",
    "run",
    "deserialize_map",
    "reserve_rehash",
    "fold",
    "call_once",
    "search",
    "insert",
    "park",
    "process",
];

/// A call tree walked at random: hot paths repeat, cold ones branch, as sampled programs do.
pub struct Workload {
    rng: Rng,
    symbols: Vec<String>,
    min_depth: usize,
    max_depth: usize,
    /// How often a function calls something else than usual, in 1/64.
    spread: usize,
}

impl Workload {
    pub fn new(
        seed: u64,
        symbols: usize,
        (min_depth, max_depth): (usize, usize),
        spread: usize,
    ) -> Self {
        let mut rng = Rng::new(seed);
        let symbols = (0..symbols)
            .map(|i| {
                let module = MODULES[rng.below(MODULES.len())];
                let function = FUNCTIONS[rng.below(FUNCTIONS.len())];
                format!("{module}::{function}{i}")
            })
            .collect();
        Self { rng, symbols, min_depth, max_depth, spread }
    }

    /// One stack, outermost frame first, as indexes into the symbol table.
    fn stack(&mut self) -> Vec<usize> {
        let depth = self.min_depth + self.rng.below(self.max_depth - self.min_depth + 1);
        let mut stack = vec![0];
        while stack.len() < depth {
            // Mostly branch 0; otherwise branch 1 half the time, branch 2 a quarter, and so on.
            let usual = self.rng.below(64) >= self.spread;
            let other = u64::from((self.rng.next_u64() | 8).trailing_zeros()) + 1;
            let branch = if usual { 0 } else { other };
            let parent = stack[stack.len() - 1] as u64;
            let mut child = Rng::new((parent << 16) ^ ((stack.len() as u64) << 8) ^ branch);
            stack.push(child.below(self.symbols.len()));
        }
        stack
    }

    /// `perf script` text with the default fields, one event per sample.
    pub fn perf_script(&mut self, samples: usize) -> String {
        let mut out = String::new();
        for i in 0..samples {
            let stack = self.stack();
            let micros = 1_000_000_000 + i * 1000;
            let (secs, frac) = (micros / 1_000_000, micros % 1_000_000);
            let _ = writeln!(
                out,
                "app {} [{:03}] {secs}.{frac:06}:     250000 cycles:u: ",
                4242 + i % 8,
                i % 8
            );
            for &s in stack.iter().rev() {
                let addr = 0x55d0_c000_0000_u64 + s as u64 * 4096 + self.rng.next_u64() % 4000;
                let _ = writeln!(
                    out,
                    "\t{addr:16x} {}+0x{:x} (/usr/local/bin/app)",
                    self.symbols[s],
                    addr % 4096
                );
            }
            out.push('\n');
        }
        out
    }

    /// Folded stacks (`a;b;c 12`), sorted and merged, as a collapser writes them.
    pub fn folded(&mut self, samples: usize) -> String {
        let mut lines: Vec<String> = (0..samples)
            .map(|_| {
                let stack = self.stack();
                let mut line = String::from("app");
                for s in stack {
                    line.push(';');
                    line.push_str(&self.symbols[s]);
                }
                line
            })
            .collect();
        lines.sort_unstable();
        let mut out = String::new();
        let mut i = 0;
        while i < lines.len() {
            let same = lines[i..].iter().take_while(|l| **l == lines[i]).count();
            let _ = writeln!(out, "{} {same}", lines[i]);
            i += same;
        }
        out
    }
}
