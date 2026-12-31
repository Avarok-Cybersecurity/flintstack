//! Which colour a frame gets: the special names, the differential scale, the palette map and the
//! three ways to turn a name into numbers.

use super::super::merge::{Frame, Frames};
use super::super::Options;
use super::{Color, Palette, PaletteMap};

/// 2^64 as a 32-bit float: the end of the range of the random numbers.
const RANGE: f32 = 18_446_744_073_709_551_616.0;

enum Numbers {
    Random(Xorshift),
    Deterministic,
    Hash,
}

/// Gives every frame its colour. Random colours depend on the order of the calls.
pub(in crate::flamegraph) struct Colorizer<'m> {
    palette: Palette,
    numbers: Numbers,
    map: Option<&'m mut PaletteMap>,
    diffusion: bool,
    negate: bool,
    total: u64,
    max_delta: u64,
}

impl<'m> Colorizer<'m> {
    pub(in crate::flamegraph) fn new(
        opt: &Options<'_>,
        map: Option<&'m mut PaletteMap>,
        frames: &Frames<'_>,
    ) -> Self {
        let numbers = if opt.hash {
            Numbers::Hash
        } else if opt.deterministic {
            Numbers::Deterministic
        } else {
            Numbers::Random(Xorshift(1234))
        };
        Self {
            palette: opt.colors,
            numbers,
            map,
            diffusion: opt.color_diffusion,
            negate: opt.negate_differentials,
            total: frames.total,
            max_delta: frames.max_delta,
        }
    }

    /// Gives the palette map back.
    pub(in crate::flamegraph) fn into_map(self) -> Option<&'m mut PaletteMap> {
        self.map
    }

    pub(in crate::flamegraph) fn color(&mut self, frame: &Frame<'_>) -> Color {
        match frame.name {
            "--" => return grey(160),
            "-" => return grey(200),
            _ => {}
        }
        if self.diffusion {
            return by_width(frame.width, self.total);
        }
        if let Some(delta) = frame.delta {
            let delta = if self.negate { delta.wrapping_neg() } else { delta };
            return by_delta(delta, self.max_delta);
        }
        if let Some(color) = self.map.as_ref().and_then(|map| map.get(frame.name)) {
            return color;
        }
        let numbers = match &mut self.numbers {
            Numbers::Random(random) => [random.next(), random.next(), random.next()],
            Numbers::Deterministic => name_numbers(frame.name),
            Numbers::Hash => prefix_numbers(frame.name),
        };
        let color = self.palette.color(frame.name, numbers);
        if let Some(map) = &mut self.map {
            map.insert(frame.name, color);
        }
        color
    }
}

fn grey(level: u8) -> Color {
    Color { r: level, g: level, b: level }
}

/// Wide frames are red, narrow ones fade to white.
fn by_width(width: u64, total: u64) -> Color {
    let share = (2000.0 * (width as f64 / total as f64).sqrt()) as u32;
    if share == 0 {
        return grey(250);
    }
    let level = (100 + 150 * (2000 - i64::from(share)) / 2000) as u8;
    Color { r: 255, g: level, b: level }
}

/// Red for more, blue for less, stronger the larger the change.
fn by_delta(delta: i64, max: u64) -> Color {
    let left = max - delta.unsigned_abs().min(max);
    let level = (100 + u128::from(left) * 150 / u128::from(max)) as u8;
    match delta.signum() {
        0 => grey(250),
        1 => Color { r: 255, g: level, b: level },
        _ => Color { r: level, g: level, b: 255 },
    }
}

/// A 64-bit xorshift generator with a fixed start, so that every run gives the same file.
struct Xorshift(u64);

impl Xorshift {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as f32 / RANGE
    }
}

/// Three numbers from the FNV-1a hash of the name.
fn name_numbers(name: &str) -> [f32; 3] {
    const PRIME: u64 = 0x100_0000_01b3;
    let hash = name
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, b| (hash ^ u64::from(b)).wrapping_mul(PRIME));
    let second = hash.wrapping_mul(PRIME);
    [hash, second, second.wrapping_mul(PRIME)].map(|h| h as f32 / RANGE)
}

/// Numbers that are close for names with the same beginning and end.
fn prefix_numbers(name: &str) -> [f32; 3] {
    let bytes = name.as_bytes();
    let forward = match bytes.iter().skip(1).position(|&b| b == b'`') {
        Some(at) => &bytes[at + 2..],
        None => bytes,
    };
    // The reversed name starts after its first backtick, so it ends before the last one here.
    let backward = match bytes.iter().rev().skip(1).position(|&b| b == b'`') {
        Some(at) => &bytes[..bytes.len() - at - 2],
        None => bytes,
    };
    let start = weigh(forward.iter());
    let end = weigh(backward.iter().rev());
    [start, end, end]
}

fn weigh<'b>(bytes: impl Iterator<Item = &'b u8>) -> f32 {
    let (mut sum, mut max, mut weight) = (0.0_f32, 1.0_f32, 1.0_f32);
    for (&byte, modulus) in bytes.zip(10_u8..13) {
        sum += weight * (f32::from(byte % modulus) / f32::from(modulus - 1));
        max += weight;
        weight *= 0.7;
    }
    1.0 - sum / max
}
