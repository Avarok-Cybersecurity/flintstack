//! Counts per distinct stack, for the formats with many samples.
//!
//! A line of the profile becomes a *unit*: the frames it stands for, usually one. Units and stacks
//! are numbered, so a repeated sample costs one hash per line and one per stack. Text is built
//! once, at the end.

use std::cmp::Ordering;
use std::io::{self, Write};

use crate::util::hash::Seed;
use crate::util::number::{integer, FLUSH};
use crate::util::table::SliceTable;

/// The part of a profile that one thread has read.
pub(super) struct Stacks {
    seed: Seed,
    /// Raw text to unit.
    keys: SliceTable<u8>,
    /// The frames of all units, each unit's joined by `;`.
    text: String,
    /// Where each unit ends in `text`.
    ends: Vec<usize>,
    /// Stacks as units, leaf first.
    stacks: SliceTable<u32>,
    counts: Vec<u64>,
}

impl Stacks {
    pub(super) fn new(seed: Seed) -> Self {
        Self {
            seed,
            keys: SliceTable::new(),
            text: String::new(),
            ends: Vec::new(),
            stacks: SliceTable::new(),
            counts: Vec::new(),
        }
    }

    /// The unit for a raw text of a kind. `make` appends its frames when the text is seen first.
    /// The flag says whether that happened. No text may be another one split differently.
    pub(super) fn unit(
        &mut self,
        kind: u8,
        key: [&[u8]; 2],
        make: impl FnOnce(&mut String),
    ) -> (u32, bool) {
        let hash =
            self.seed.combine(self.seed.bytes(key[0]), self.seed.bytes(key[1]) ^ u64::from(kind));
        let (unit, new) = self.keys.insert(hash, &[&[kind], key[0], key[1]]);
        if new {
            make(&mut self.text);
            self.ends.push(self.text.len());
        }
        (unit, new)
    }

    /// Adds a stack of units, leaf first.
    pub(super) fn add(&mut self, units: &[u32], count: u64) {
        let (stack, new) = self.stacks.insert(self.seed.ids(units), &[units]);
        if new {
            self.counts.push(count);
        } else {
            let total = &mut self.counts[stack as usize];
            *total = total.wrapping_add(count);
        }
    }

    fn unit_text(&self, unit: usize) -> &str {
        let start = if unit == 0 { 0 } else { self.ends[unit - 1] };
        &self.text[start..self.ends[unit]]
    }
}

/// Every stack as numbers whose order is the byte order of the finished lines.
struct Ranked {
    items: Vec<u32>,
    stacks: Vec<Stack>,
}

struct Stack {
    start: usize,
    end: usize,
    count: u64,
}

/// Merges the parts and writes the folded lines, sorted by bytes.
pub(super) fn write<W: Write>(parts: &[Stacks], mut writer: W) -> io::Result<()> {
    let (frames, unit_frames) = all_frames(parts);
    let (inner, last, names) = ranks(&frames);
    let mut ranked = Ranked { items: Vec::new(), stacks: Vec::new() };
    for (part, unit_frames) in parts.iter().zip(&unit_frames) {
        ranked.add(part, unit_frames, &inner, &last);
    }
    let Ranked { items, mut stacks } = ranked;
    let of = |stack: &Stack| &items[stack.start..stack.end];
    stacks.sort_unstable_by(|a, b| of(a).cmp(of(b)));

    let mut out = Vec::with_capacity(FLUSH * 2);
    let mut same = stacks.iter().peekable();
    while let Some(stack) = same.next() {
        let mut count = stack.count;
        while let Some(twin) = same.next_if(|next| of(next) == of(stack)) {
            count = count.wrapping_add(twin.count);
        }
        for (i, &rank) in of(stack).iter().enumerate() {
            if i > 0 {
                out.push(b';');
            }
            out.extend_from_slice(frames.get(names[rank as usize]));
        }
        out.push(b' ');
        integer(&mut out, count);
        out.push(b'\n');
        if out.len() >= FLUSH {
            writer.write_all(&out)?;
            out.clear();
        }
    }
    writer.write_all(&out)?;
    writer.flush()
}

/// The frames of each unit of one part.
struct UnitFrames {
    frames: Vec<u32>,
    ends: Vec<usize>,
}

/// Numbers the frames of all parts together.
fn all_frames(parts: &[Stacks]) -> (SliceTable<u8>, Vec<UnitFrames>) {
    let mut table = SliceTable::new();
    let units = parts.iter().map(|part| {
        let mut units = UnitFrames { frames: Vec::new(), ends: Vec::new() };
        for unit in 0..part.ends.len() {
            for frame in part.unit_text(unit).split(';') {
                let frame = frame.as_bytes();
                units.frames.push(table.insert(parts[0].seed.bytes(frame), &[frame]).0);
            }
            units.ends.push(units.frames.len());
        }
        units
    });
    let units = units.collect();
    (table, units)
}

/// The rank of each frame inside a stack and at its end, and the frame for each rank.
///
/// A frame inside a stack is followed by `;`, which sorts among the letters of longer names; at the
/// end of a stack nothing follows, which sorts before everything.
fn ranks(frames: &SliceTable<u8>) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
    let count = frames.len() as u32;
    let mut order: Vec<(u32, bool)> = (0..count).flat_map(|f| [(f, false), (f, true)]).collect();
    order.sort_unstable_by(|&(a, a_last), &(b, b_last)| {
        let (a, b) = (frames.get(a), frames.get(b));
        let shared = a.len().min(b.len());
        let next = |name: &[u8], last: bool| match name.get(shared) {
            Some(byte) => i16::from(*byte),
            None if last => -1,
            None => i16::from(b';'),
        };
        match a[..shared].cmp(&b[..shared]) {
            Ordering::Equal => next(a, a_last).cmp(&next(b, b_last)),
            unequal => unequal,
        }
    });
    let mut inner = vec![0; count as usize];
    let mut last = vec![0; count as usize];
    for (rank, &(frame, is_last)) in order.iter().enumerate() {
        let ranks = if is_last { &mut last } else { &mut inner };
        ranks[frame as usize] = rank as u32;
    }
    (inner, last, order.into_iter().map(|(frame, _)| frame).collect())
}

impl Ranked {
    fn add(&mut self, part: &Stacks, units: &UnitFrames, inner: &[u32], last: &[u32]) {
        for (stack, &count) in part.counts.iter().enumerate() {
            let start = self.items.len();
            let mut leaf = None;
            for &unit in part.stacks.get(stack as u32).iter().rev() {
                let unit = unit as usize;
                let from = if unit == 0 { 0 } else { units.ends[unit - 1] };
                for &frame in &units.frames[from..units.ends[unit]] {
                    self.items.push(inner[frame as usize]);
                    leaf = Some(frame);
                }
            }
            if let (Some(frame), Some(item)) = (leaf, self.items.last_mut()) {
                *item = last[frame as usize];
            }
            self.stacks.push(Stack { start, end: self.items.len(), count });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_in_byte_order_and_equal_text_is_added_up() {
        let inputs =
            ["a;b", "a", "a b", "a;b c", "a b;c", "a:", "a;", "a<x", "a;b", "é;a", "A", ""];
        let seed = Seed::random();
        let mut parts = [Stacks::new(seed), Stacks::new(seed)];
        for (i, line) in inputs.iter().enumerate() {
            let part = &mut parts[i % 2];
            // As one unit in one part, frame by frame in the other.
            let whole = [line.as_bytes(), &b"whole"[..]];
            let units: Vec<u32> = if i % 2 == 0 {
                vec![part.unit(0, whole, |out| out.push_str(line)).0]
            } else {
                line.rsplit(';')
                    .map(|f| part.unit(0, [f.as_bytes(), &b""[..]], |out| out.push_str(f)).0)
                    .collect()
            };
            part.add(&units, 1);
        }
        let mut out = Vec::new();
        write(&parts, &mut out).unwrap();
        let mut want: Vec<&str> = inputs.to_vec();
        want.sort_unstable();
        want.dedup();
        let want: String = want
            .iter()
            .map(|l| format!("{l} {}\n", inputs.iter().filter(|i| *i == l).count()))
            .collect();
        assert_eq!(String::from_utf8(out).unwrap(), want);
    }
}
