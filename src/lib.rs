//! Flame graphs and profiler stack folding.
//!
//! flintstack is a drop-in replacement for the `inferno` crate 0.12: the same modules, types,
//! options and defaults, so a dependent changes one line of its `Cargo.toml`:
//!
//! ```toml
//! inferno = { package = "flintstack", version = "=0.1.1" }
//! ```
//!
//! Work happens in two steps. [`collapse`] turns a profiler's own output into folded stacks, one
//! `root;caller;leaf count` line per distinct stack. [`flamegraph`] turns folded stacks into an
//! interactive SVG. [`differential`] merges two folded profiles into one that shows the change.
//!
//! ```
//! use flintstack::flamegraph::{from_lines, Options};
//!
//! let mut options = Options::default();
//! options.title = "Startup".to_string();
//!
//! let mut svg = Vec::new();
//! from_lines(&mut options, ["main;parse 30", "main;run;eval 70"], &mut svg)?;
//! assert!(String::from_utf8_lossy(&svg).contains("eval (70 samples, 70.00%)"));
//! # Ok::<(), std::io::Error>(())
//! ```
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod collapse;
pub mod differential;
pub mod flamegraph;

mod util;
