//! Any bytes in any format: no panic, the same answer on every run and for every number of
//! threads, and whatever comes out can be drawn. The first byte chooses the format,
//! and whether the input is repeated until there is work for four threads.
#![no_main]

use flintstack::collapse::{
    dtrace, ghcprof, guess, perf, recursive, sample, vsprof, vtune, xctrace, Collapse,
};
use flintstack::flamegraph::{from_reader, Options};
use libfuzzer_sys::fuzz_target;

fn fold(kind: u8, threads: usize, input: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let result = match kind {
        0 => {
            let mut options = perf::Options::default();
            options.nthreads = threads;
            perf::Folder::from(options).collapse(input, &mut out)
        }
        1 => {
            let mut options = dtrace::Options::default();
            options.nthreads = threads;
            dtrace::Folder::from(options).collapse(input, &mut out)
        }
        2 => {
            let mut options = recursive::Options::default();
            options.nthreads = threads;
            recursive::Folder::from(options).collapse(input, &mut out)
        }
        3 => {
            let mut options = guess::Options::default();
            options.nthreads = threads;
            guess::Folder::from(options).collapse(input, &mut out)
        }
        4 => sample::Folder::default().collapse(input, &mut out),
        5 => vtune::Folder::default().collapse(input, &mut out),
        6 => vsprof::Folder::default().collapse(input, &mut out),
        7 => xctrace::Folder::default().collapse(input, &mut out),
        _ => ghcprof::Folder::default().collapse(input, &mut out),
    };
    result.map(|()| out).map_err(|error| error.to_string())
}

const LONG: usize = 200 << 10;

fuzz_target!(|data: &[u8]| {
    let Some((&first, input)) = data.split_first() else { return };
    let kind = first % 9;
    // Threads get work from 128 KiB on. An input of that size takes its time, so not every one is.
    let long = if first >= 128 && kind < 4 { LONG / input.len().max(1) + 1 } else { 1 };
    let input = &input.repeat(long)[..];
    let one = fold(kind, 1, input);
    let four = fold(kind, 4, input);
    // Which of several faults is reported may depend on the threads; whether one is may not.
    assert_eq!(one.is_ok(), four.is_ok());
    if let (Ok(one), Ok(four)) = (one, four) {
        assert_eq!(one, four);
        let _ = from_reader(&mut Options::default(), &one[..], std::io::sink());
    }
});
