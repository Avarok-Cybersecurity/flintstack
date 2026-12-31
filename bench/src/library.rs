//! The same calls on both libraries; only the crate name differs.

/// The outputs of one call.
pub type Output = Vec<u8>;

#[derive(Clone, Copy)]
pub enum Kind {
    Flintstack,
    Inferno,
}

pub trait Library {
    const NAME: &'static str;
    const VERSION: &'static str;
    const NEW: Kind;
}

pub struct Flintstack;
pub struct Inferno;

impl Library for Flintstack {
    const NAME: &'static str = "flintstack";
    const VERSION: &'static str = "0.1.0";
    const NEW: Kind = Kind::Flintstack;
}

impl Library for Inferno {
    const NAME: &'static str = "inferno";
    const VERSION: &'static str = "0.12.8";
    const NEW: Kind = Kind::Inferno;
}

macro_rules! calls {
    ($module:ident, $library:ident) => {
        pub mod $module {
            use $library::collapse::{dtrace, guess, perf, recursive, xctrace, Collapse};
            use $library::{differential, flamegraph};

            use super::Output;

            fn fold(mut folder: impl Collapse, input: &str) -> Output {
                let mut out = Vec::new();
                folder.collapse(input.as_bytes(), &mut out).unwrap();
                out
            }

            pub fn perf(input: &[String], threads: usize) -> Output {
                let mut options = perf::Options::default();
                options.nthreads = threads;
                fold(perf::Folder::from(options), &input[0])
            }

            pub fn dtrace(input: &[String], threads: usize) -> Output {
                let mut options = dtrace::Options::default();
                options.nthreads = threads;
                fold(dtrace::Folder::from(options), &input[0])
            }

            pub fn recursive(input: &[String], threads: usize) -> Output {
                let mut options = recursive::Options::default();
                options.nthreads = threads;
                fold(recursive::Folder::from(options), &input[0])
            }

            pub fn guess(input: &[String], threads: usize) -> Output {
                let mut options = guess::Options::default();
                options.nthreads = threads;
                fold(guess::Folder::from(options), &input[0])
            }

            pub fn xctrace(input: &[String], _threads: usize) -> Output {
                fold(xctrace::Folder::default(), &input[0])
            }

            pub fn svg(input: &[String], _threads: usize) -> Output {
                let mut out = Vec::new();
                let mut options = flamegraph::Options::default();
                flamegraph::from_reader(&mut options, input[0].as_bytes(), &mut out).unwrap();
                out
            }

            pub fn diff(input: &[String], _threads: usize) -> Output {
                let mut out = Vec::new();
                let options = differential::Options::default();
                let (before, after) = (input[0].as_bytes(), input[1].as_bytes());
                differential::from_readers(options, before, after, &mut out).unwrap();
                out
            }

            /// perf output to SVG, as `cargo flamegraph` does it.
            pub fn whole(input: &[String], threads: usize) -> Output {
                let folded = String::from_utf8(perf(input, threads)).unwrap();
                svg(&[folded], threads)
            }
        }
    };
}

calls!(ours, flintstack);
calls!(theirs, inferno);
