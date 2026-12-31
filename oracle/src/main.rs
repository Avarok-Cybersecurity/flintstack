//! `flintstack-oracle <area|all> <cases> [seed]`: exits 1 at the first difference of an area.
#![forbid(unsafe_code)]

mod areas;
mod library;
mod mutate;
mod run;
mod words;

use std::process::ExitCode;

use flintstack_gen::Rng;
use library::{ours, theirs};
use mutate::{mutate, shrink};
use run::Outcome;

fn seeds(area: &str) -> Vec<Vec<u8>> {
    let dir = format!("{}/../docs/spec/cases/{area}", env!("CARGO_MANIFEST_DIR"));
    let mut paths: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    paths.sort();
    paths.retain(|p| p.extension().is_some_and(|e| e == "in" || e == "in2"));
    paths.iter().map(|p| std::fs::read(p).unwrap()).collect()
}

/// Our outcome and the original's for one input and one set of options.
fn both(area: &str, bits: u64, input: &[u8]) -> [Outcome; 2] {
    let mut input = input.to_vec();
    if ["sample", "vtune", "vsprof"].contains(&area) && !input.ends_with(b"\n") {
        input.push(b'\n');
    }
    let input = &input[..];
    let ours = run::run(|out| ours::call(area, bits, input, out));
    let theirs = run::run(|out| theirs::call(area, bits, input, out));
    if ["dtrace", "sample", "vtune", "vsprof", "xctrace", "ghcprof", "guess"].contains(&area) {
        return [ours.without_words(), theirs.without_words()];
    }
    [ours, theirs]
}

/// Doubled quotes and a missing level in Visual Studio tables, which neither library reads as CSV
/// does, and an inlined DTrace function without a name are left out. So are damaged XML declarations,
/// invalid text for `guess`, which the original looks at in larger pieces, and lines that have another count once their stack is reversed.
fn comparable(area: &str, input: &[u8]) -> bool {
    let has = |text: &[u8]| input.windows(text.len()).any(|part| part == text);
    match area {
        "vsprof" => {
            let after_quote =
                |w: &[u8]| w[0] != b',' && w[1] == b'"' && w[2].is_ascii_alphanumeric();
            !has(b"\"\"") && !has(b"\n,") && !has(b"\".") && !input.windows(3).any(after_quote)
        }
        "dtrace" => dtrace(input),
        "guess" => {
            let text = std::str::from_utf8(input).is_ok_and(|text| !text.contains(['\t', '\r']));
            text && declared(input)
                && dtrace(input)
                && !input.split(|b| *b == b'\n').any(is_nameless)
        }
        "flamegraph" => {
            !has("\u{a0}".as_bytes())
                && !input.split(|b| !b.is_ascii_digit()).any(|digits| digits.len() > 15)
                && !has(b"\t")
                && !has(b"\r")
                && !input.split(|b| *b == b'\n').any(count_moves)
        }
        "ghcprof" => input.split(|b| *b == b'\n').all(|line| !is_header(line) || line.is_ascii()),
        "perf" => {
            let mut lines = input.split(|b| *b == b'\n');
            !input.contains(&b':') || !lines.any(is_nameless)
        }
        "xctrace" => {
            input.split(|b| *b == b'<').filter(|t| t.starts_with(b"trace-query-result")).count()
                == 1
                && String::from_utf8_lossy(input).split('<').skip(1).all(is_tag)
        }
        _ => true,
    }
}

/// An event line without a name: the original counts it with the period of the event before it.
fn is_nameless(line: &[u8]) -> bool {
    let number =
        |word: &[u8]| !word.is_empty() && word.iter().all(|b| b.is_ascii_digit() || *b == b'/');
    let mut words = line.trim_ascii_end().split(|b| *b == b' ').skip(1);
    !line.contains(&b':') && words.any(number)
}

/// Not a function without a name before its offset.
fn dtrace(input: &[u8]) -> bool {
    let has = |text: &[u8]| input.windows(text.len()).any(|part| part == text);
    let mut lines = input.split(|b| *b == b'\n');
    !has(b"->+") && !has(b"+->") && !lines.any(|line| line.trim_ascii_start().starts_with(b"+"))
}

fn is_header(line: &[u8]) -> bool {
    line.windows(11).any(|part| part == b"COST CENTRE")
}

/// `name key="value" key='value'>`, after the `<`.
fn is_tag(text: &str) -> bool {
    let Some((tag, _)) = text.split_once('>') else { return false };
    let mut rest = tag.trim_start_matches(['?', '/']);
    rest = rest.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '-');
    while !["", "/", "?"].contains(&rest) {
        let Some((key, value)) = rest.split_once('=') else { return false };
        let word = |c: char| c.is_ascii_alphanumeric() || c == '-';
        if !key.starts_with(' ') || !key.trim_start().chars().all(word) || key.trim().is_empty() {
            return false;
        }
        let Some(quote) = value.chars().next().filter(|c| ['"', '\''].contains(c)) else {
            return false;
        };
        let Some((_, after)) = value[1..].split_once(quote) else { return false };
        rest = after;
    }
    true
}

/// No XML, or XML that begins as `xctrace` writes it.
fn declared(input: &[u8]) -> bool {
    let count = |text: &[u8]| input.windows(text.len()).filter(|part| *part == text).count();
    let at_start = usize::from(input.starts_with(b"<?xml version=\"1.0\"?>\n<trace-query-result>"));
    count(b"<?xml") == at_start && count(b"<trace-query-result") == at_start
}

/// The original reads a reversed line again, so spaces beside a `;`, a second
/// space or a dot, or spaces in the first frame may move the count.
fn count_moves(line: &[u8]) -> bool {
    let beside = |pair: &[u8]| [b" ;", b"; ", b"  ", b" ."].iter().any(|p| pair == *p);
    let first = line.split(|b| *b == b';').next().unwrap_or_default();
    line.windows(2).any(beside) || (line.contains(&b';') && first.contains(&b' '))
}

/// The original panics on some input; there is nothing to compare then, but we must not. Our XML
/// reader checks less than a full one, so broken XML that the original refuses may pass. For Visual
/// Studio, which malformed numbers are errors is left to the golden cases.
fn differs(area: &str, [ours, theirs]: &[Outcome; 2]) -> bool {
    let one_refuses = match area {
        "xctrace" => !ours.is_error() && theirs.is_error(),
        "vsprof" => ours.is_error() != theirs.is_error(),
        _ => false,
    };
    if one_refuses {
        return *ours == Outcome::Panic;
    }
    *ours == Outcome::Panic || (*theirs != Outcome::Panic && ours != theirs)
}

fn check(area: &areas::Area, cases: usize, seed: u64) -> bool {
    let name = area.name;
    let seeds = seeds(name);
    let mut rng = Rng::new(seed);
    let mut original_panics = 0_usize;
    for case in 0..cases {
        let input = mutate(&mut rng, &seeds, area.words);
        let bits = rng.next_u64();
        let outcomes = both(name, bits, &input);
        original_panics += usize::from(outcomes[1] == Outcome::Panic);
        if comparable(name, &input) && differs(name, &outcomes) {
            let small = shrink(&input, |input| {
                comparable(name, input) && differs(name, &both(name, bits, input))
            });
            let [ours, theirs] = both(name, bits, &small);
            println!(
                "{name}: case {case} of seed {seed} differs, options {}",
                ours::describe(name, bits)
            );
            println!("input:    {:?}", String::from_utf8_lossy(&small));
            let [ours, theirs] = ours.compare(&theirs);
            println!("inferno:  {theirs}\nours:     {ours}");
            return false;
        }
        let Ok(text) = std::str::from_utf8(&input) else { continue };
        if !comparable("guess", &input) {
            continue;
        }
        if !declared(&input) || (name == "xctrace" && !text.starts_with("<?xml")) {
            continue;
        }
        let answers = run::quiet(|| (ours::applicable(text), theirs::applicable(text)));
        if let Some((ours, theirs)) = answers.filter(|(ours, theirs)| ours != theirs) {
            println!(
                "{name}: is_applicable differs at case {case} of seed {seed}\ninput: {text:?}"
            );
            println!("inferno: {theirs:?}\nours:    {ours:?}");
            return false;
        }
    }
    println!("{name}: {cases} cases equal ({original_panics} where the original panics)");
    true
}

fn main() -> ExitCode {
    run::start();
    let mut args = std::env::args().skip(1);
    let wanted = args.next().expect("an area or `all`");
    let cases = args.next().and_then(|n| n.parse().ok()).expect("a number of cases");
    let seed = args.next().map_or(1, |n| n.parse().expect("a seed"));
    let chosen: Vec<_> =
        areas::AREAS.iter().filter(|a| wanted == "all" || a.name == wanted).collect();
    assert!(!chosen.is_empty(), "no area {wanted}");
    let equal = chosen.iter().filter(|area| check(area, cases, seed)).count();
    if equal == chosen.len() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
