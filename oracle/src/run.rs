//! Runs one call and keeps everything a caller can see of it.

use std::fmt;
use std::io;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Mutex;
use std::thread;

static MESSAGES: Mutex<Vec<String>> = Mutex::new(Vec::new());

struct Keep;

impl log::Log for Keep {
    fn enabled(&self, _: &log::Metadata<'_>) -> bool {
        true
    }
    fn log(&self, record: &log::Record<'_>) {
        MESSAGES.lock().unwrap().push(format!("{} {}", record.level(), record.args()));
    }
    fn flush(&self) {}
}

/// Messages are kept, panics are silent.
pub fn start() {
    log::set_logger(&Keep).unwrap();
    log::set_max_level(log::LevelFilter::Info);
    std::panic::set_hook(Box::new(|_| {}));
}

#[derive(PartialEq)]
pub enum Outcome {
    Panic,
    Done { output: String, error: Option<String>, messages: Vec<String> },
}

impl Outcome {
    pub fn is_error(&self) -> bool {
        matches!(self, Self::Done { error: Some(_), .. })
    }

    /// Keeps only that there was an error, not its words. A broken line can have several faults, and
    /// which one is named first is not compared.
    pub fn without_words(self) -> Self {
        match self {
            Self::Done { output, error, messages } => {
                Self::Done { output, error: error.map(|_| "some error".to_string()), messages }
            }
            Self::Panic => Self::Panic,
        }
    }

    /// Both outcomes around the first place where they differ.
    pub fn compare(&self, other: &Self) -> [String; 2] {
        let texts = [self.to_string(), other.to_string()];
        let same = texts[0].bytes().zip(texts[1].bytes()).take_while(|(a, b)| a == b).count();
        texts.map(|text| {
            let around: Vec<u8> = text.bytes().skip(same.saturating_sub(120)).take(400).collect();
            String::from_utf8_lossy(&around).into_owned()
        })
    }
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Panic => write!(f, "panic"),
            Self::Done { output, error, messages } => {
                write!(f, "{output:?} error {error:?} log {messages:?}")
            }
        }
    }
}

/// The text between the script tags belongs to each library and is never shown or compared, unless
/// the option `no_javascript` left only a few values in it.
fn without_script(svg: String) -> String {
    let (Some(start), Some(end)) = (svg.find("<script"), svg.find("</script>")) else { return svg };
    if end - start < 700 {
        return svg;
    }
    format!("{}{}", &svg[..start], &svg[end..])
}

/// Every call has a thread of its own: the original keeps the state of its random colours from one
/// graph to the next on a thread, so only the first graph has the documented colours.
pub fn run(call: impl FnOnce(&mut Vec<u8>) -> io::Result<()> + Send) -> Outcome {
    MESSAGES.lock().unwrap().clear();
    let mut output = Vec::new();
    let result = thread::scope(|scope| scope.spawn(|| call(&mut output)).join());
    let Ok(result) = result else { return Outcome::Panic };
    // Neither the order of messages from several threads nor that of a notice about the input counts.
    let mut messages = std::mem::take(&mut *MESSAGES.lock().unwrap());
    messages.sort();
    Outcome::Done {
        output: without_script(String::from_utf8_lossy(&output).into_owned()),
        error: result.err().map(|e| format!("{:?} {e}", e.kind())),
        messages,
    }
}

/// `None` if the call panics.
pub fn quiet<T>(call: impl FnOnce() -> T) -> Option<T> {
    catch_unwind(AssertUnwindSafe(call)).ok()
}
