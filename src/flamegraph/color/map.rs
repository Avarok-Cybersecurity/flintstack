//! Colours that stay the same from one graph to the next.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::Path;

use log::warn;

use super::Color;

/// A colour for each known name, kept in a file with one `name->rgb(r,g,b)` per line.
///
/// ```
/// use flintstack::flamegraph::color::{Color, PaletteMap};
///
/// let map = PaletteMap::from_reader(&mut &b"main->rgb(10,20,30)\n"[..])?;
/// assert_eq!(map.get("main"), Some(Color::new(10, 20, 30)));
/// # Ok::<(), std::io::Error>(())
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PaletteMap(BTreeMap<String, Color>);

impl PaletteMap {
    /// The colour of a name.
    pub fn get(&self, func: &str) -> Option<Color> {
        self.0.get(func).copied()
    }

    /// Sets the colour of a name and returns the one it had.
    pub fn insert<S: ToString>(&mut self, func: S, color: Color) -> Option<Color> {
        self.0.insert(func.to_string(), color)
    }

    /// Every name with its colour, sorted by name.
    pub fn iter(&self) -> impl Iterator<Item = (&str, Color)> {
        self.0.iter().map(|(name, color)| (name.as_str(), *color))
    }

    /// Reads the file format. Lines in another form are skipped with a warning.
    pub fn from_reader(reader: &mut dyn BufRead) -> io::Result<Self> {
        let mut map = Self::default();
        let mut ignored = 0_usize;
        for line in reader.lines() {
            match parse(&line?) {
                Some((name, color)) => {
                    map.insert(name, color);
                }
                None => ignored += 1,
            }
        }
        if ignored > 0 {
            warn!("Ignored {ignored} lines with invalid format");
        }
        Ok(map)
    }

    /// Writes the file format, sorted by name.
    pub fn to_writer(&self, writer: &mut dyn Write) -> io::Result<()> {
        for (name, color) in self.iter() {
            writeln!(writer, "{name}->rgb({},{},{})", color.r, color.g, color.b)?;
        }
        Ok(())
    }

    /// Reads a file; a file that does not exist gives an empty map.
    pub fn load_from_file_or_empty(path: &dyn AsRef<Path>) -> io::Result<Self> {
        match File::open(path) {
            Ok(file) => Self::from_reader(&mut BufReader::new(file)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }

    /// Writes a file, replacing its old content.
    pub fn save_to_file(&self, path: &dyn AsRef<Path>) -> io::Result<()> {
        let mut file = BufWriter::new(File::create(path)?);
        self.to_writer(&mut file)?;
        file.flush()
    }
}

fn parse(line: &str) -> Option<(&str, Color)> {
    let (name, color) = line.split_once("->")?;
    let numbers = color.trim_end().strip_prefix("rgb(")?.strip_suffix(')')?;
    let mut channels = numbers.split(',').map(|n| n.trim().parse::<u8>().ok());
    let mut next = || channels.next().flatten();
    let color = Color { r: next()?, g: next()?, b: next()? };
    channels.next().is_none().then_some((name, color))
}
