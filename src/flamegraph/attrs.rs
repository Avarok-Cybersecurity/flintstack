//! Per-function attributes read from a file.

use std::borrow::Cow;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

use log::warn;

/// Extra SVG attributes for frames, by function name.
///
/// One function per line: the name, then `attribute=value` fields, all separated by tabs. `title`
/// replaces the tooltip, `href` makes the frame a link, and `target`, `class` and `id` are written
/// on the element. `g_extra` and `a_extra` hold any other attributes as `name="value"`, separated by
/// spaces.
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
    pub(super) list: Vec<(Cow<'static, str>, String)>,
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
            attrs.field(function, name.trim(), value.trim());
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

    fn field(&mut self, function: &str, name: &str, value: &str) {
        match name {
            "title" => self.title = Some(value.to_string()),
            "href" => self.set(function, LINK.into(), value),
            "target" => self.set(function, "target".into(), value),
            "class" => self.set(function, "class".into(), value),
            "id" => self.set(function, "id".into(), value),
            "g_extra" | "a_extra" => self.extra(function, value),
            "" => {}
            _ => warn!("invalid attribute {name} found for {function}"),
        }
    }

    fn set(&mut self, function: &str, name: Cow<'static, str>, value: &str) {
        match self.list.iter_mut().find(|(known, _)| *known == name) {
            Some((_, old)) => {
                warn!(
                    "duplicate attribute `{name}` in nameattr file for `{function}`; \
                     replacing value \"{old}\" with \"{value}\""
                );
                *old = value.to_string();
            }
            None => self.list.push((name, value.to_string())),
        }
    }

    /// Reads `name="value"` pairs. Warns about the same mistakes as inferno; a name with a character
    /// that XML does not allow in one is left out.
    fn extra(&mut self, function: &str, text: &str) {
        let inner = text.strip_prefix('"').and_then(|text| text.strip_suffix('"'));
        let mut rest = inner.unwrap_or(text).trim_end();
        loop {
            rest = rest.trim_start();
            let Some(end) = rest.find(|c: char| c == '=' || c.is_whitespace()) else {
                if rest.is_empty() {
                    warn!("\"=\" found with no name in extra attributes");
                }
                return;
            };
            let name = &rest[..end];
            if name.is_empty() {
                warn!("\"=\" found with no name in extra attributes");
                return;
            }
            let Some(value) = rest[end..].trim_start().strip_prefix('=') else {
                let hint = "did you mean to quote the value?";
                warn!("extra attribute {name} has no value ({hint})");
                rest = &rest[end..];
                continue;
            };
            let value = value.trim_start();
            let end = match value.strip_prefix('"') {
                Some(quoted) => match quoted.find('"') {
                    Some(end) => end + 1,
                    None => {
                        warn!("no end quote found for extra attribute {name}");
                        return;
                    }
                },
                None => value.find(char::is_whitespace).unwrap_or(value.len()),
            };
            if value.is_empty() {
                warn!("no value after \"=\" for extra attribute {name}");
            }
            if !name.contains(['"', '\'', '<', '>', '&', '/']) {
                let value = value[..end].strip_prefix('"').unwrap_or(&value[..end]);
                self.set(function, name.to_string().into(), value);
            }
            rest = &value[end..];
        }
    }

    /// A link opens in the whole window unless the file says otherwise.
    fn finish(&mut self) {
        if self.is_link() && !self.list.iter().any(|(name, _)| *name == "target") {
            self.list.push(("target".into(), "_top".to_string()));
        }
    }
}
