//! The named palettes.

use std::str::FromStr;

use super::{names, BackgroundColor, Color};

/// A palette with one hue.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BasicPalette {
    /// Red to yellow.
    Hot,
    /// Green to blue-green, for memory.
    Mem,
    /// Shades of blue, for input and output.
    Io,
    /// Shades of red.
    Red,
    /// Shades of green.
    Green,
    /// Shades of blue.
    Blue,
    /// Shades of aqua.
    Aqua,
    /// Shades of yellow.
    Yellow,
    /// Shades of purple.
    Purple,
    /// Shades of orange.
    Orange,
}

/// A palette that picks the hue by what kind of code a name belongs to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MultiPalette {
    /// Java: compiled, inlined, kernel, C++ and other code.
    Java,
    /// JavaScript: builtins, modules, kernel, C++ and other code.
    Js,
    /// Perl: Perl, kernel, C++ and other code.
    Perl,
    /// Python: installed packages, the standard library and other code.
    Python,
    /// Rust: the standard library, async code, crates and other code.
    Rust,
    /// Everything in aqua.
    Wakeup,
}

/// The palette of a graph. Parse it from one of [`Palette::VARIANTS`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Palette {
    /// One hue.
    Basic(BasicPalette),
    /// The hue depends on the name.
    Multi(MultiPalette),
}

const NAMED: [(&str, Palette); 16] = [
    ("aqua", Palette::Basic(BasicPalette::Aqua)),
    ("blue", Palette::Basic(BasicPalette::Blue)),
    ("green", Palette::Basic(BasicPalette::Green)),
    ("hot", Palette::Basic(BasicPalette::Hot)),
    ("io", Palette::Basic(BasicPalette::Io)),
    ("java", Palette::Multi(MultiPalette::Java)),
    ("js", Palette::Multi(MultiPalette::Js)),
    ("mem", Palette::Basic(BasicPalette::Mem)),
    ("orange", Palette::Basic(BasicPalette::Orange)),
    ("perl", Palette::Multi(MultiPalette::Perl)),
    ("python", Palette::Multi(MultiPalette::Python)),
    ("purple", Palette::Basic(BasicPalette::Purple)),
    ("red", Palette::Basic(BasicPalette::Red)),
    ("rust", Palette::Multi(MultiPalette::Rust)),
    ("wakeup", Palette::Multi(MultiPalette::Wakeup)),
    ("yellow", Palette::Basic(BasicPalette::Yellow)),
];

const NAMES: [&str; NAMED.len()] = {
    let mut names = [""; NAMED.len()];
    let mut i = 0;
    while i < NAMED.len() {
        names[i] = NAMED[i].0;
        i += 1;
    }
    names
};

impl Palette {
    /// The name of every palette.
    pub const VARIANTS: &'static [&'static str] = &NAMES;

    /// The background that goes with the palette.
    pub(crate) fn background(self) -> BackgroundColor {
        match self {
            Self::Basic(BasicPalette::Mem) => BackgroundColor::Green,
            Self::Basic(BasicPalette::Io) | Self::Multi(MultiPalette::Wakeup) => {
                BackgroundColor::Blue
            }
            Self::Basic(BasicPalette::Hot) | Self::Multi(_) => BackgroundColor::Yellow,
            Self::Basic(_) => BackgroundColor::Grey,
        }
    }

    /// The colour of `name` for three numbers in 0..1.
    pub(super) fn color(self, name: &str, v: [f32; 3]) -> Color {
        let basic = match self {
            Self::Basic(basic) => basic,
            Self::Multi(multi) => names::hue(multi, name),
        };
        basic.color(v)
    }
}

impl Default for Palette {
    fn default() -> Self {
        Self::Basic(BasicPalette::Hot)
    }
}

impl FromStr for Palette {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        NAMED
            .iter()
            .find(|(name, _)| *name == s)
            .map(|(_, palette)| *palette)
            .ok_or_else(|| format!("unknown color palette: {s}"))
    }
}

impl BasicPalette {
    fn color(self, [v1, v2, v3]: [f32; 3]) -> Color {
        let at = |base: u8, range: u8, v: f32| base.saturating_add((f32::from(range) * v) as u8);
        let (r, g, b) = match self {
            Self::Hot => (at(205, 50, v3), at(0, 230, v1), at(0, 55, v2)),
            Self::Mem => (0, at(190, 50, v2), at(0, 210, v1)),
            Self::Io => (at(80, 60, v1), at(80, 60, v1), at(190, 55, v2)),
            Self::Red => (at(200, 55, v1), at(50, 80, v1), at(50, 80, v1)),
            Self::Green => (at(50, 60, v1), at(200, 55, v1), at(50, 60, v1)),
            Self::Blue => (at(80, 60, v1), at(80, 60, v1), at(205, 50, v1)),
            Self::Aqua => (at(50, 60, v1), at(165, 55, v1), at(165, 55, v1)),
            Self::Yellow => (at(175, 55, v1), at(175, 55, v1), at(50, 20, v1)),
            Self::Purple => (at(190, 65, v1), at(80, 60, v1), at(190, 65, v1)),
            Self::Orange => (at(190, 65, v1), at(90, 65, v1), 0),
        };
        Color { r, g, b }
    }
}
