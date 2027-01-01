//! One profile, folded and drawn inside WebAssembly; the caller compares the bytes with those of
//! the native example (`examples/perf_to_svg.rs`), which draws the same profile.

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

fn draw() -> std::io::Result<Vec<u8>> {
    let mut folded = Vec::new();
    perf::Folder::from(perf::Options::default()).collapse(SAMPLE.as_bytes(), &mut folded)?;
    let mut options = Options::default();
    options.title = "Where the time goes".to_string();
    options.count_name = "cycles".to_string();
    let mut svg = Vec::new();
    from_reader(&mut options, &folded[..], &mut svg)?;
    Ok(svg)
}

/// The address of the finished SVG in the high half, its length in the low half; 0 on an error.
#[no_mangle]
pub extern "C" fn svg() -> u64 {
    let Ok(svg) = draw() else { return 0 };
    let svg: &'static [u8] = Box::leak(svg.into_boxed_slice());
    ((svg.as_ptr() as u64) << 32) | svg.len() as u64
}
