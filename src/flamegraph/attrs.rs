//! Per-function attributes read from a file.

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

use log::warn;

/// Extra SVG attributes for frames, by function name.
///
/// One function per line: the name, then `attribute=value` fields, all separated by tabs. `title`
/// replaces the tooltip, `href` makes the frame a link, and `target`, `class` and `id` are written
/// on the element.
///
/// ```
/// use flintstack::flamegraph::{from_lines, FuncFrameAttrsMap, Options};
///
/// let mut options = Options::default();
/// options.func_frameattrs = FuncFrameAttrsMap::from_reader(&b"main\tclass=entry"[..])?;
/// let mut svg = Vec::new();
/// from_lines(&mut options, ["main 1"], &mut svg)?;
/// assert!(String::from_utf8_lossy(&svg).contains("<g class=\"entry\"><title>main "));
/// # Ok::<(), std::io::Error>(())
/// ```
#[derive(Debug, Default, Eq, PartialEq)]
pub struct FuncFrameAttrsMap(HashMap<String, FrameAttrs>);

#[derive(Debug, Default, Eq, PartialEq)]
pub(super) struct FrameAttrs {
    pub(super) title: Option<String>,
    /// Name and value, in the order of the file. `href` is stored as `xlink:href`.
    pub(super) list: Vec<(&'static str, String)>,
}

/// The name of the link attribute in the output.
const LINK: &str = "xlink:href";

impl FuncFrameAttrsMap {
    /// Reads the attributes from a file.
    pub fn from_file(path: &Path) -> io::Result<FuncFrameAttrsMap> {
        Self::from_reader(BufReader::new(File::open(path)?))
    }

    /// Reads the attributes from any reader.
    pub fn from_reader<R: BufRead>(reader: R) -> io::Result<FuncFrameAttrsMap> {
        let mut map = Self::default();
        for line in reader.lines() {
            map.add_line(line?.trim());
        }
        for attrs in map.0.values_mut() {
            attrs.finish();
        }
        Ok(map)
    }

    fn add_line(&mut self, line: &str) {
        if line.is_empty() {
            return;
        }
        let mut fields = line.split('\t');
        let function = fields.next().unwrap_or_default().trim();
        let attrs = self.0.entry(function.to_string()).or_default();
        for (name, value) in fields.filter_map(|field| field.split_once('=')) {
            attrs.set(function, name.trim(), value.trim());
        }
    }

    pub(super) fn get(&self, function: &str) -> Option<&FrameAttrs> {
        if self.0.is_empty() {
            return None;
        }
        self.0.get(function)
    }
}

impl FrameAttrs {
    pub(super) fn is_link(&self) -> bool {
        self.list.iter().any(|(name, _)| *name == LINK)
    }

    fn set(&mut self, function: &str, name: &str, value: &str) {
        let key = match name {
            "title" => {
                if let Some(old) = self.title.replace(value.to_string()) {
                    warn_duplicate(function, name, &old, value);
                }
                return;
            }
            "href" => LINK,
            "target" => "target",
            "class" => "class",
            "id" => "id",
            "" | "g_extra" | "a_extra" => return,
            _ => {
                warn!("invalid attribute {name} found for {function}");
                return;
            }
        };
        match self.list.iter_mut().find(|(known, _)| *known == key) {
            Some((_, old)) => {
                warn_duplicate(function, name, old, value);
                *old = value.to_string();
            }
            None => self.list.push((key, value.to_string())),
        }
    }

    /// A link opens in the whole window unless the file says otherwise.
    fn finish(&mut self) {
        if self.is_link() && !self.list.iter().any(|(name, _)| *name == "target") {
            self.list.push(("target", "_top".to_string()));
        }
    }
}

fn warn_duplicate(function: &str, name: &str, old: &str, new: &str) {
    warn!(
        "duplicate attribute `{name}` in nameattr file for `{function}`; \
         replacing value \"{old}\" with \"{new}\""
    );
}
