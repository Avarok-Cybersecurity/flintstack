//! `flintstack-bench list` prints the workloads. `flintstack-bench <workload> <library> <threads>`
//! prints one JSON line: the median time of five runs after a warm-up, in this process, from input
//! in memory to output in memory, and the memory the first run added at its peak (Linux only).
//! `list-real` and the `real-*` workloads need the recordings of `scripts/bench/record.sh`;
//! `<workload> same <threads>` fails unless both libraries give the same output.
#![forbid(unsafe_code)]

mod library;
mod workloads;

use std::hint::black_box;
use std::time::Instant;

use library::{Flintstack, Inferno, Library};
use workloads::{Workload, REAL, WORKLOADS};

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

fn find(name: &str) -> &'static Workload {
    WORKLOADS.iter().chain(REAL).find(|w| w.name == name).expect("a workload")
}

/// The script in a graph is each library's own and is not compared.
fn without_script(output: Vec<u8>) -> String {
    let text = String::from_utf8(output).expect("output in UTF-8");
    match (text.find("<script"), text.find("</script>")) {
        (Some(start), Some(end)) => format!("{}{}", &text[..start], &text[end..]),
        _ => text,
    }
}

fn same(workload: &Workload, threads: usize) {
    let input = (workload.input)();
    let [ours, theirs] = [Flintstack::NEW, Inferno::NEW]
        .map(|kind| without_script((workload.run)(kind, &input, threads)));
    if let Some((line, (a, b))) =
        ours.lines().zip(theirs.lines()).enumerate().find(|(_, (a, b))| a != b)
    {
        panic!("{} differs in line {}:\n{a}\n{b}", workload.name, line + 1);
    }
    assert_eq!(ours.len(), theirs.len(), "{}: one output is longer", workload.name);
    println!("{}: the same {} bytes", workload.name, ours.len());
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["list"] => WORKLOADS.iter().for_each(|w| println!("{} {}", w.name, w.parallel)),
        ["list-real"] => REAL.iter().for_each(|w| println!("{} {}", w.name, w.parallel)),
        [name, library, threads] => {
            let workload = find(name);
            let threads = threads.parse().expect("a number of threads");
            match library {
                "same" => same(workload, threads),
                "flintstack" => measure::<Flintstack>(workload, threads),
                "inferno" => measure::<Inferno>(workload, threads),
                _ => panic!("no library {library}"),
            }
        }
        _ => panic!(
            "usage: flintstack-bench list | list-real | <workload> <library | same> <threads>"
        ),
    }
}
