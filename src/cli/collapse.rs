//! `collapse-perf` and the other formats

use flintstack::collapse::{
    dtrace, ghcprof, guess, perf, recursive, sample, vsprof, vtune, xctrace, Collapse,
};

use crate::args::{Args, Failure, Opt, Program, MESSAGES};

const THREADS: Opt =
    Opt::value("nthreads", "UINT", "Threads to use [default: all cores]").short('n');
const NO_MODULES: Opt = Opt::flag("no-modules", "Leave out the module of each function");

/// `$options` with the values of `$args` in the named fields.
macro_rules! set {
    ($options:ty, $args:expr, $($field:ident = $value:expr),*) => {{
        let mut options = <$options>::default();
        $(options.$field = $value;)*
        if let Some(threads) = $args.get("nthreads")? {
            options.nthreads = threads;
        }
        options
    }};
}

pub fn programs() -> Vec<Program> {
    let program = |name, about, own: &[Opt], run| Program {
        name,
        about,
        paths: "[PATH]",
        path_count: (0, 1),
        options: own.iter().chain(&MESSAGES).copied().collect(),
        conflicts: &[],
        run,
    };
    vec![
        program("collapse-perf", "Fold the output of perf script", &PERF, |args| {
            let all = args.has("all");
            let options = set!(
                perf::Options,
                args,
                include_pid = args.has("pid"),
                include_tid = args.has("tid"),
                include_addrs = args.has("addrs"),
                annotate_jit = all || args.has("jit"),
                annotate_kernel = all || args.has("kernel"),
                event_filter = args.text("event-filter").map(str::to_string),
                skip_after = args.all("skip-after")
            );
            fold(perf::Folder::from(options), args)
        }),
        program("collapse-dtrace", "Fold DTrace stack aggregations", &DTRACE, |args| {
            let options = set!(dtrace::Options, args, includeoffset = args.has("includeoffset"));
            fold(dtrace::Folder::from(options), args)
        }),
        program(
            "collapse-sample",
            "Fold the output of the macOS program sample",
            &[NO_MODULES],
            |args| {
                let mut options = sample::Options::default();
                options.no_modules = args.has("no-modules");
                fold(sample::Folder::from(options), args)
            },
        ),
        program("collapse-vtune", "Fold a VTune top-down report in CSV", &[NO_MODULES], |args| {
            let mut options = vtune::Options::default();
            options.no_modules = args.has("no-modules");
            fold(vtune::Folder::from(options), args)
        }),
        program("collapse-vsprof", "Fold a Visual Studio call tree summary", &[], |args| {
            fold(vsprof::Folder::default(), args)
        }),
        program("collapse-xctrace", "Fold an xctrace time profile in XML", &[], |args| {
            fold(xctrace::Folder::default(), args)
        }),
        Program {
            conflicts: &[&["time", "ticks", "bytes"]],
            ..program("collapse-ghcprof", "Fold a GHC .prof report", &GHC, |args| {
                let mut options = ghcprof::Options::default();
                if args.has("ticks") {
                    options.source = ghcprof::Source::Ticks;
                } else if args.has("bytes") {
                    options.source = ghcprof::Source::Bytes;
                }
                fold(ghcprof::Folder::from(options), args)
            })
        },
        program(
            "collapse-recursive",
            "Merge direct recursion in folded stacks",
            &[THREADS],
            |args| fold(recursive::Folder::from(set!(recursive::Options, args,)), args),
        ),
        program("collapse-guess", "Find the format of a profile and fold it", &[THREADS], |args| {
            fold(guess::Folder::from(set!(guess::Options, args,)), args)
        }),
    ]
}

const PERF: [Opt; 9] = [
    Opt::flag("pid", "Add the process number to the process name"),
    Opt::flag("tid", "Add the process and thread numbers to the process name"),
    Opt::flag("addrs", "Show the address of functions without a name"),
    Opt::flag("jit", "Mark functions from a just-in-time compiler with _[j]"),
    Opt::flag("kernel", "Mark kernel functions with _[k]"),
    Opt::flag("all", "The same as --jit --kernel"),
    Opt::value("event-filter", "STRING", "Count only this event [default: the first one]"),
    Opt::value("skip-after", "STRING", "Leave out the callers of this function; repeatable")
        .repeats(),
    THREADS,
];

const DTRACE: [Opt; 2] =
    [Opt::flag("includeoffset", "Keep the offset of every function but the leaf"), THREADS];

const GHC: [Opt; 3] = [
    Opt::flag("time", "Count own time in percent, times ten [default]"),
    Opt::flag("ticks", "Count own ticks"),
    Opt::flag("bytes", "Count own allocated bytes"),
];

fn fold(mut folder: impl Collapse, args: &Args) -> Result<(), Failure> {
    Ok(folder.collapse_file_to_stdout(args.paths.first())?)
}
