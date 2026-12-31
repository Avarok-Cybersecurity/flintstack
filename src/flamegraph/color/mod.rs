mod map;
mod mode;
mod names;
mod palette;

use std::fmt;
use std::str::FromStr;

pub use map::PaletteMap;
pub(super) use mode::Colorizer;
pub use palette::{BasicPalette, MultiPalette, Palette};

/// An RGB colour with eight bits per channel.
pub type Color = rgb::RGB8;

/// Background behind the graph, a gradient from top to bottom.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BackgroundColor {
    /// Grey to yellow.
    #[default]
    Yellow,
    /// Grey to blue.
    Blue,
    /// Grey to green.
    Green,
    /// Light grey.
    Grey,
    /// One colour.
    Flat(Color),
}

impl BackgroundColor {
    /// The colours at the top and at the bottom.
    pub(super) fn gradient(self) -> (Color, Color) {
        let (top, bottom) = match self {
            Self::Yellow => ([0xee, 0xee, 0xee], [0xee, 0xee, 0xb0]),
            Self::Blue => ([0xee, 0xee, 0xee], [0xe0, 0xe0, 0xff]),
            Self::Green => ([0xee, 0xf2, 0xee], [0xe0, 0xff, 0xe0]),
            Self::Grey => ([0xf8, 0xf8, 0xf8], [0xe8, 0xe8, 0xe8]),
            Self::Flat(color) => return (color, color),
        };
        (top.into(), bottom.into())
    }
}

impl FromStr for BackgroundColor {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        match s {
            "yellow" => Ok(Self::Yellow),
            "blue" => Ok(Self::Blue),
            "green" => Ok(Self::Green),
            "grey" => Ok(Self::Grey),
            _ => parse_hex_color(s)
                .map(Self::Flat)
                .ok_or_else(|| format!("unknown background color: {s}")),
        }
    }
}

/// Outline of the frames.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StrokeColor {
    /// An outline in this colour.
    Color(Color),
    /// No outline.
    None,
}

impl FromStr for StrokeColor {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        match s {
            "none" => Ok(Self::None),
            _ => parse_hex_color(s).map(Self::Color).ok_or_else(|| unknown(s)),
        }
    }
}

/// Colour of frames that match a search. Parse it from `#rrggbb`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SearchColor(Color);

impl SearchColor {
    pub(super) const STANDARD: Self = Self(Color { r: 0xe6, g: 0, b: 0xe6 });
}

impl FromStr for SearchColor {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        parse_hex_color(s).map(Self).ok_or_else(|| unknown(s))
    }
}

impl fmt::Display for SearchColor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "rgb({},{},{})", self.0.r, self.0.g, self.0.b)
    }
}

fn unknown(s: &str) -> String {
    format!("unknown color: {s}")
}

/// Parses `#rrggbb`. Anything else is `None`.
///
/// ```
/// use flintstack::flamegraph::color::{parse_hex_color, Color};
///
/// assert_eq!(parse_hex_color("#0aFF00"), Some(Color::new(10, 255, 0)));
/// assert_eq!(parse_hex_color("0aff00"), None);
/// ```
pub fn parse_hex_color(s: &str) -> Option<Color> {
    let digits = s.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let value = u32::from_str_radix(digits, 16).ok()?;
    let [_, r, g, b] = value.to_be_bytes();
    Some(Color { r, g, b })
}
