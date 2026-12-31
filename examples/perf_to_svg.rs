//! From `perf script` output to an interactive flame graph.
//!
//! `cargo run --example perf_to_svg -- out.perf graph.svg`; without arguments a small sample is
//! drawn and nothing is written.

use std::fs;
use std::io;

use flintstack::collapse::{perf, Collapse};
use flintstack::flamegraph::{from_reader, Options};

const SAMPLE: &str = "\
app 1 1.0:  100 cycles:
\t55d0 app::parse+0x10 (/usr/bin/app)
\t55c0 app::main+0x20 (/usr/bin/app)

app 1 1.1:  300 cycles:
\t55e0 app::render+0x08 (/usr/bin/app)
\t55c0 app::main+0x20 (/usr/bin/app)

";

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let input = match args.first() {
        Some(path) => fs::read(path)?,
        None => SAMPLE.as_bytes().to_vec(),
    };

    // One line per distinct stack: `app;app::main;app::parse 100`.
    let mut folded = Vec::new();
    perf::Folder::from(perf::Options::default()).collapse(&input[..], &mut folded)?;

    let mut options = Options::default();
    options.title = "Where the time goes".to_string();
    options.count_name = "cycles".to_string();
    let mut svg = Vec::new();
    from_reader(&mut options, &folded[..], &mut svg)?;

    match args.get(1) {
        Some(path) => fs::write(path, svg)?,
        None => {
            assert_eq!(folded, b"app;app::main;app::parse 100\napp;app::main;app::render 300\n");
            assert!(String::from_utf8_lossy(&svg).contains("app::render (300 cycles, 75.00%)"));
            println!("{}", String::from_utf8_lossy(&folded));
        }
    }
    Ok(())
}
