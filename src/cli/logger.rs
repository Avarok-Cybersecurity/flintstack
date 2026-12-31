//! Messages on standard error.

use log::{Level, LevelFilter, Log, Metadata, Record};

struct Stderr;

impl Log for Stderr {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &Record<'_>) {
        let level = record.level();
        let pad = if matches!(level, Level::Warn | Level::Info) { " " } else { "" };
        let text = record.args().to_string().replace('\n', "\n    ");
        eprintln!("[{level}{pad} {}] {text}", record.target());
    }

    fn flush(&self) {}
}

/// `RUST_LOG` can name a level when neither option is given.
pub fn start(quiet: bool, verbose: usize) {
    let level = match (quiet, verbose) {
        (true, _) => LevelFilter::Off,
        (_, 0) => {
            let wanted = std::env::var("RUST_LOG").ok();
            wanted.and_then(|level| level.parse().ok()).unwrap_or(LevelFilter::Warn)
        }
        (_, 1) => LevelFilter::Info,
        (_, 2) => LevelFilter::Debug,
        _ => LevelFilter::Trace,
    };
    if log::set_logger(&Stderr).is_ok() {
        log::set_max_level(level);
    }
}
