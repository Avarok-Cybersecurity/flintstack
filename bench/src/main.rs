//! `flintstack-bench list` prints the workloads. `flintstack-bench <workload> <library> <threads>`
//! prints one JSON line: the median time of five runs after a warm-up, in this process, from input
//! in memory to output in memory, and the memory the first run added at its peak (Linux only).
#![forbid(unsafe_code)]

mod library;
mod workloads;

use std::hint::black_box;
use std::time::Instant;

use library::{Flintstack, Inferno, Library};
use workloads::{Workload, WORKLOADS};

const SAMPLES: usize = 5;

/// Bytes from a line such as `VmHWM:     1234 kB`; `None` where there is no `/proc`.
fn status(field: &str) -> Option<u64> {
    let text = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = text.lines().find_map(|line| line.strip_prefix(field))?;
    Some(line.split_whitespace().next()?.parse::<u64>().ok()? * 1024)
}

fn measure<L: Library>(workload: &Workload, threads: usize) {
    let input = (workload.input)();
    let before = status("VmRSS:");
    let first = (workload.run)(L::NEW, &input, threads);
    let added = status("VmHWM:").zip(before).map(|(peak, before)| peak.saturating_sub(before));
    let output_bytes = first.len();
    drop(first);
    let mut times: Vec<f64> = (0..SAMPLES)
        .map(|_| {
            let start = Instant::now();
            black_box((workload.run)(L::NEW, black_box(&input), threads));
            start.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    times.sort_by(f64::total_cmp);
    println!(
        "{{\"workload\":\"{}\",\"library\":\"{}\",\"version\":\"{}\",\"threads\":{threads},\
         \"inputBytes\":{},\"outputBytes\":{output_bytes},\"ms\":{:.4},\"peakBytes\":{},\"samples\":{SAMPLES}}}",
        workload.name,
        L::NAME,
        L::VERSION,
        input.iter().map(String::len).sum::<usize>(),
        times[SAMPLES / 2],
        added.map_or("null".to_string(), |bytes| bytes.to_string()),
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["list"] => WORKLOADS.iter().for_each(|w| println!("{} {}", w.name, w.parallel)),
        [name, library, threads] => {
            let workload = WORKLOADS.iter().find(|w| w.name == name).expect("a workload");
            let threads = threads.parse().expect("a number of threads");
            match library {
                "flintstack" => measure::<Flintstack>(workload, threads),
                "inferno" => measure::<Inferno>(workload, threads),
                _ => panic!("no library {library}"),
            }
        }
        _ => panic!("usage: flintstack-bench list | <workload> <library> <threads>"),
    }
}
