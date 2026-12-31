//! Options and paths of a command.

use std::ffi::OsString;
use std::io;
use std::path::PathBuf;
use std::str::FromStr;

/// Why a command ended early.
pub enum Failure {
    /// Not a failure: this text was asked for.
    Help(String),
    Usage(String),
    Io(io::Error),
}

impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// An option of a command.
#[derive(Clone, Copy)]
pub struct Opt {
    long: &'static str,
    short: Option<char>,
    value: Option<&'static str>,
    repeats: bool,
    help: &'static str,
}

impl Opt {
    pub const fn flag(long: &'static str, help: &'static str) -> Self {
        Self { long, short: None, value: None, repeats: false, help }
    }

    pub const fn value(long: &'static str, value: &'static str, help: &'static str) -> Self {
        Self { long, short: None, value: Some(value), repeats: false, help }
    }

    pub const fn short(self, short: char) -> Self {
        Self { short: Some(short), ..self }
    }

    pub const fn repeats(self) -> Self {
        Self { repeats: true, ..self }
    }
}

/// How much a command says about what it does.
pub const MESSAGES: [Opt; 2] = [
    Opt::flag("quiet", "Show no messages").short('q'),
    Opt::flag("verbose", "Show more messages").short('v').repeats(),
];

pub struct Program {
    pub name: &'static str,
    pub about: &'static str,
    /// The paths, as they are shown in the usage line.
    pub paths: &'static str,
    /// The smallest and largest number of paths.
    pub path_count: (usize, usize),
    pub options: Vec<Opt>,
    /// Options that exclude each other.
    pub conflicts: &'static [&'static [&'static str]],
    pub run: fn(&Args) -> Result<(), Failure>,
}

#[derive(Default)]
pub struct Args {
    options: Vec<(&'static str, String)>,
    pub paths: Vec<PathBuf>,
}

impl Program {
    pub fn parse(&self, argv: impl Iterator<Item = OsString>) -> Result<Args, Failure> {
        let mut args = Args::default();
        let mut argv = argv;
        let mut only_paths = false;
        while let Some(arg) = argv.next() {
            let text = arg.to_string_lossy();
            if only_paths || text == "-" || !text.starts_with('-') {
                args.paths.push(PathBuf::from(&arg));
            } else if text == "--" {
                only_paths = true;
            } else if text == "--help" || text == "-h" {
                return Err(Failure::Help(self.help()));
            } else {
                self.option(&text, &mut argv, &mut args)?;
            }
        }
        for group in self.conflicts {
            let used: Vec<_> = group.iter().filter(|name| args.count(name) > 0).collect();
            if let [first, second, ..] = used[..] {
                return self
                    .usage(format!("the argument '--{first}' cannot be used with '--{second}'"));
            }
        }
        let (least, most) = self.path_count;
        if args.paths.len() < least {
            return self.usage(format!("missing paths: {}", self.paths));
        }
        match args.paths.get(most) {
            Some(extra) => self.usage(format!("unexpected argument '{}' found", extra.display())),
            None => Ok(args),
        }
    }

    /// `--name`, `--name=value`, `--name value`, `-n value`, `-nvalue` and `-qv`.
    fn option(
        &self,
        text: &str,
        argv: &mut impl Iterator<Item = OsString>,
        args: &mut Args,
    ) -> Result<(), Failure> {
        let unknown = || self.usage(format!("unexpected argument '{text}' found"));
        if let Some(long) = text.strip_prefix("--") {
            let (name, value) = match long.split_once('=') {
                Some((name, value)) => (name, Some(value.to_string())),
                None => (long, None),
            };
            let Some(opt) = self.options.iter().find(|opt| opt.long == name) else {
                return unknown();
            };
            return self.push(opt, value, argv, args);
        }
        let mut letters = text[1..].chars();
        while let Some(letter) = letters.next() {
            let Some(opt) = self.options.iter().find(|opt| opt.short == Some(letter)) else {
                return unknown();
            };
            let rest = letters.as_str();
            let attached = opt.value.is_some() && !rest.is_empty();
            let value = attached.then(|| rest.strip_prefix('=').unwrap_or(rest).to_string());
            self.push(opt, value, argv, args)?;
            if attached {
                break;
            }
        }
        Ok(())
    }

    fn push(
        &self,
        opt: &Opt,
        value: Option<String>,
        argv: &mut impl Iterator<Item = OsString>,
        args: &mut Args,
    ) -> Result<(), Failure> {
        if !opt.repeats && args.count(opt.long) > 0 {
            return self
                .usage(format!("the argument '--{}' cannot be used multiple times", opt.long));
        }
        let value = match (opt.value, value) {
            (None, None) => String::new(),
            (None, Some(_)) => return self.usage(format!("'--{}' takes no value", opt.long)),
            (Some(_), Some(value)) => value,
            (Some(name), None) => match argv.next() {
                Some(value) if !value.to_string_lossy().starts_with('-') => {
                    value.to_string_lossy().into_owned()
                }
                _ => {
                    return self.usage(format!("a value is required for '--{} <{name}>'", opt.long))
                }
            },
        };
        args.options.push((opt.long, value));
        Ok(())
    }

    fn usage<T>(&self, problem: String) -> Result<T, Failure> {
        Err(Failure::Usage(format!("{problem}\n\nFor more information, try '--help'.")))
    }

    fn help(&self) -> String {
        let mut text = format!(
            "{}\n\nUsage: flintstack {} [OPTIONS] {}\n\nOptions:\n",
            self.about, self.name, self.paths
        );
        for opt in &self.options {
            let short = opt.short.map_or_else(|| "    ".to_string(), |c| format!("-{c}, "));
            let value = opt.value.map_or_else(String::new, |value| format!(" <{value}>"));
            text.push_str(&format!(
                "  {:<32} {}\n",
                format!("{short}--{}{value}", opt.long),
                opt.help
            ));
        }
        text.push_str(&format!("  {:<32} Show this text\n", "-h, --help"));
        text
    }
}

impl Args {
    /// How often an option was given.
    pub fn count(&self, name: &str) -> usize {
        self.options.iter().filter(|(option, _)| *option == name).count()
    }

    pub fn has(&self, name: &str) -> bool {
        self.count(name) > 0
    }

    /// Every value of an option.
    pub fn all(&self, name: &str) -> Vec<String> {
        self.options
            .iter()
            .filter(|(option, _)| *option == name)
            .map(|(_, value)| value.clone())
            .collect()
    }

    pub fn text(&self, name: &str) -> Option<&str> {
        self.options.iter().find(|(option, _)| *option == name).map(|(_, value)| value.as_str())
    }

    /// The value of an option in its own type.
    pub fn get<T>(&self, name: &str) -> Result<Option<T>, Failure>
    where
        T: FromStr,
        T::Err: std::fmt::Display,
    {
        self.get_with(name, |text| text.parse().map_err(|e: T::Err| e.to_string()))
    }

    pub fn get_with<T>(
        &self,
        name: &str,
        parse: impl Fn(&str) -> Result<T, String>,
    ) -> Result<Option<T>, Failure> {
        let Some(text) = self.text(name) else { return Ok(None) };
        parse(text).map(Some).map_err(|reason| {
            Failure::Usage(format!(
                "invalid value '{text}' for '--{name}': {reason}\n\nFor more information, try '--help'."
            ))
        })
    }
}
