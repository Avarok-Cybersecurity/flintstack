//! Every case of the specification, run through the program and compared byte for byte.
#![cfg(feature = "cli")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

/// Far more than any case needs; a program that waits for input must fail the test, not stop it.
const LIMIT: Duration = Duration::from_secs(10);

fn finish(program: &mut Command) -> Output {
    let program = program.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = program.spawn().unwrap();
    let start = Instant::now();
    // Every output here is smaller than a pipe's buffer or read after a quick exit.
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() > LIMIT {
            child.kill().unwrap();
            panic!("still running after {LIMIT:?}: {program:?}");
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    child.wait_with_output().unwrap()
}

fn cases() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/spec/cases");
    let mut cases: Vec<PathBuf> = fs::read_dir(root)
        .unwrap()
        .flat_map(|area| fs::read_dir(area.unwrap().path()).unwrap())
        .map(|file| file.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "in"))
        .collect();
    cases.sort();
    cases
}

fn run(case: &Path) -> Output {
    let area = case.parent().unwrap().file_name().unwrap().to_str().unwrap();
    let command = match area {
        "flamegraph" => "flamegraph".to_string(),
        "diff" => "diff-folded".to_string(),
        format => format!("collapse-{format}"),
    };
    let mut program = Command::new(env!("CARGO_BIN_EXE_flintstack"));
    program.arg(command);
    if let Ok(args) = fs::read_to_string(case.with_extension("args")) {
        for arg in args.lines() {
            match arg.strip_prefix('@') {
                Some(extension) => program.arg(case.with_extension(extension)),
                None => program.arg(arg),
            };
        }
    }
    program.arg(case);
    if area == "diff" {
        program.arg(case.with_extension("in2"));
    }
    finish(&mut program)
}

/// Removes what stands between the script tags: that text is ours.
fn without_script(svg: &str) -> String {
    const START: &str = "<script type=\"text/ecmascript\">";
    match svg
        .split_once(START)
        .and_then(|(head, rest)| Some((head, rest.split_once("</script>")?.1)))
    {
        Some((head, tail)) => format!("{head}{START}</script>{tail}"),
        None => svg.to_string(),
    }
}

/// `[WARN  target] text` as `WARN text`.
fn without_target(messages: &str) -> String {
    let lines = messages.lines().map(|line| {
        let split = line.strip_prefix('[').and_then(|line| line.split_once("] "));
        match split.and_then(|(head, text)| Some((head.split_once(' ')?.0, text))) {
            Some((level, text)) => format!("{level} {text}\n"),
            None => format!("{line}\n"),
        }
    });
    lines.collect()
}

#[test]
fn every_case_gives_the_specified_bytes() {
    let cases = cases();
    assert!(cases.len() >= 124, "only {} cases found", cases.len());
    let mut failed = Vec::new();
    for case in &cases {
        let name = case.strip_prefix(env!("CARGO_MANIFEST_DIR")).unwrap().display().to_string();
        let output = run(case);
        let stdout = without_script(&String::from_utf8(output.stdout).unwrap());
        if stdout != fs::read_to_string(case.with_extension("out")).unwrap() {
            failed.push(format!("{name}: output"));
        }
        let expected =
            fs::read_to_string(case.with_extension("err")).unwrap_or_else(|_| "exit 0\n".into());
        let messages = format!(
            "exit {}\n{}",
            output.status.code().unwrap(),
            without_target(&String::from_utf8(output.stderr).unwrap())
        );
        if messages.trim_end() != expected.trim_end() {
            failed.push(format!("{name}: messages\n--- want\n{expected}--- got\n{messages}"));
        }
    }
    assert!(
        failed.is_empty(),
        "{} of {} cases failed:\n{}",
        failed.len(),
        cases.len(),
        failed.join("\n")
    );
}

#[test]
fn no_command_waits_or_crashes_on_empty_input() {
    let formats =
        ["perf", "dtrace", "sample", "vtune", "vsprof", "xctrace", "ghcprof", "recursive", "guess"];
    let commands =
        formats.iter().map(|format| format!("collapse-{format}")).chain(["flamegraph".into()]);
    for command in commands {
        let output = finish(Command::new(env!("CARGO_BIN_EXE_flintstack")).arg(&command));
        let code = output.status.code();
        assert!(
            matches!(code, Some(0 | 1)),
            "{command}: {code:?} {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
