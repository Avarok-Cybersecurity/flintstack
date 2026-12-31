//! Distinct stacks as whole lines with their counts, written in byte order.

use std::io::{self, Write};

use super::hash::Seed;
use super::number::{integer, FLUSH};
use super::table::SliceTable;

/// Distinct stacks, each with `N` counts.
pub(crate) struct Counts<const N: usize> {
    seed: Seed,
    stacks: SliceTable<u8>,
    counts: Vec<[u64; N]>,
}

impl<const N: usize> Counts<N> {
    pub(crate) fn new(seed: Seed) -> Self {
        Self { seed, stacks: SliceTable::new(), counts: Vec::new() }
    }

    /// The counts of a stack, at first 0.
    pub(crate) fn of(&mut self, stack: &str) -> &mut [u64; N] {
        let stack = stack.as_bytes();
        let (index, new) = self.stacks.insert(self.seed.bytes(stack), &[stack]);
        if new {
            self.counts.push([0; N]);
        }
        &mut self.counts[index as usize]
    }

    pub(crate) fn update(&mut self, change: impl FnMut(&mut [u64; N])) {
        self.counts.iter_mut().for_each(change);
    }

    pub(crate) fn add(&mut self, stack: &str, count: u64) {
        let total = &mut self.of(stack)[0];
        *total = total.wrapping_add(count);
    }
}

/// Merges the parts and writes `stack count…` lines, sorted by the bytes of the stacks.
pub(crate) fn write<const N: usize, W: Write>(
    parts: &[Counts<N>],
    mut writer: W,
) -> io::Result<()> {
    let mut lines: Vec<(&[u8], [u64; N])> = Vec::new();
    for part in parts {
        lines.extend(part.counts.iter().zip(0..).map(|(&count, at)| (part.stacks.get(at), count)));
    }
    if !lines.windows(2).all(|pair| pair[0].0 < pair[1].0) {
        // Profiles are usually sorted already: the stable sort merges what each part brings.
        lines.sort_by_key(|line| line.0);
    }
    let mut out = Vec::with_capacity(FLUSH * 2);
    let mut lines = lines.into_iter().peekable();
    while let Some((stack, mut counts)) = lines.next() {
        while let Some((_, twin)) = lines.next_if(|next| next.0 == stack) {
            counts.iter_mut().zip(twin).for_each(|(sum, count)| *sum = sum.wrapping_add(count));
        }
        out.extend_from_slice(stack);
        for count in counts {
            out.push(b' ');
            integer(&mut out, count);
        }
        out.push(b'\n');
        if out.len() >= FLUSH {
            writer.write_all(&out)?;
            out.clear();
        }
    }
    writer.write_all(&out)?;
    writer.flush()
}

/// `text` as a whole number, optionally with a fraction, which is dropped. Sets `cut` if that lost
/// something, even if the number is then too large.
pub(crate) fn parse_count(text: &str, cut: &mut bool) -> Option<u64> {
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole) || !digits(fraction) {
        return None;
    }
    *cut |= fraction.bytes().any(|b| b != b'0');
    whole.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_are_merged_and_sorted() {
        let seed = Seed::random();
        let mut parts = [Counts::<2>::new(seed), Counts::new(seed)];
        for (part, stack, side) in
            [(0, "b", 0), (0, "a;b", 1), (1, "b", 1), (1, "a", 0), (0, "b", 0)]
        {
            parts[part].of(stack)[side] += 3;
        }
        let mut out = Vec::new();
        write(&parts, &mut out).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "a 3 0\na;b 0 3\nb 6 3\n");
    }

    #[test]
    fn counts() {
        let parse = |text| {
            let mut cut = false;
            (parse_count(text, &mut cut), cut)
        };
        assert_eq!(parse("12"), (Some(12), false));
        assert_eq!(parse("2."), (Some(2), false));
        assert_eq!(parse("2.00"), (Some(2), false));
        assert_eq!(parse("2.01"), (Some(2), true));
        assert_eq!(parse(".5"), (None, true));
        assert_eq!(parse("18446744073709551616.5"), (None, true));
        for bad in ["", "-1", "+1", "1e3", "1.2.3", "18446744073709551616", "x"] {
            assert_eq!(parse(bad), (None, false), "{bad}");
        }
    }
}
