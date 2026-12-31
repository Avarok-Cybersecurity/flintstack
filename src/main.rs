//! The command line: `flintstack <command>`, or a link named after a command.
#![forbid(unsafe_code)]

#[path = "cli/args.rs"]
mod args;
#[path = "cli/collapse.rs"]
mod collapse;
#[path = "cli/diff.rs"]
mod diff;
#[path = "cli/flamegraph.rs"]
mod flamegraph;
#[path = "cli/logger.rs"]
mod logger;

use std::ffi::OsString;
use std::path::Path;
use std::process::ExitCode;

use args::{Failure, Program};

fn programs() -> Vec<Program> {
    let mut programs = vec![flamegraph::program(), diff::program()];
    programs.extend(collapse::programs());
    programs
}

/// The command in the name of a link such as `inferno-collapse-perf`.
fn command_of(argv0: &str) -> Option<String> {
    let stem = Path::new(argv0).file_stem()?.to_str()?;
    stem.strip_prefix("inferno-").or_else(|| stem.strip_prefix("flintstack-")).map(str::to_string)
}

fn overview(programs: &[Program]) -> String {
    let mut text = String::from(
        "Flame graphs and profiler stack folding\n\nUsage: flintstack <COMMAND> [OPTIONS] [PATH]...\n\nCommands:\n",
    );
    for program in programs {
        text.push_str(&format!("  {:<20} {}\n", program.name, program.about));
    }
    text.push_str("\n`flintstack <COMMAND> --help` shows the options of a command.\n");
    text
}

fn run(argv: Vec<OsString>) -> Result<(), Failure> {
    let mut argv = argv.into_iter();
    let argv0 = argv.next().unwrap_or_default();
    let programs = programs();
    let command = match command_of(&argv0.to_string_lossy()) {
        Some(command) => command,
        None => match argv.next().map(|arg| arg.to_string_lossy().into_owned()) {
            Some(arg) if arg == "--help" || arg == "-h" || arg == "help" => {
                return Err(Failure::Help(overview(&programs)));
            }
            Some(arg) if arg == "--version" || arg == "-V" => {
                return Err(Failure::Help(
                    concat!("flintstack ", env!("CARGO_PKG_VERSION"), "\n").to_string(),
                ));
            }
            Some(command) => command,
            None => {
                return Err(Failure::Usage(format!("no command given\n\n{}", overview(&programs))))
            }
        },
    };
    let program = programs.iter().find(|program| program.name == command).ok_or_else(|| {
        Failure::Usage(format!("unknown command '{command}'\n\n{}", overview(&programs)))
    })?;
    let args = program.parse(argv)?;
    logger::start(args.count("quiet") > 0, args.count("verbose"));
    (program.run)(&args)
}

fn main() -> ExitCode {
    match run(std::env::args_os().collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failure::Help(text)) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(Failure::Usage(text)) => {
            eprintln!("error: {text}");
            ExitCode::from(2)
        }
        // The reader of the output, such as `head`, has seen enough.
        Err(Failure::Io(error)) if error.kind() == std::io::ErrorKind::BrokenPipe => {
            ExitCode::SUCCESS
        }
        Err(Failure::Io(error)) => {
            eprintln!("Error: {error:?}");
            ExitCode::FAILURE
        }
    }
}
