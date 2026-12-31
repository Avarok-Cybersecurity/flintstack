//! `diff-folded`

use std::io;

use flintstack::differential::{from_files, Options};

use crate::args::{Args, Failure, Opt, Program, MESSAGES};

pub fn program() -> Program {
    let mut options = vec![
        Opt::flag("normalize", "Scale the first profile to the total of the second").short('n'),
        Opt::flag("strip-hex", "Write numbers such as 0x1f as 0x...").short('s'),
    ];
    options.extend(MESSAGES);
    Program {
        name: "diff-folded",
        about: "Compare two folded profiles; the result is input for flamegraph",
        paths: "<BEFORE> <AFTER>",
        path_count: (2, 2),
        options,
        conflicts: &[],
        run,
    }
}

fn run(args: &Args) -> Result<(), Failure> {
    let opt = Options { normalize: args.has("normalize"), strip_hex: args.has("strip-hex") };
    Ok(from_files(opt, &args.paths[0], &args.paths[1], io::stdout().lock())?)
}
