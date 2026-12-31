//! The last step of folding: sorts the stacks and writes them as text, on several threads.

use std::io::{self, Write};
use std::thread;

use crate::util::number::{integer, FLUSH};
use crate::util::table::SliceTable;

/// Below this many frames in all stacks together, starting threads costs more than it saves.
const WORTH_THREADS: usize = 1 << 16;

/// A stack: a range of the numbers that stand for its frames, and its count.
pub(super) struct Stack {
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) count: u64,
}

impl Stack {
    fn of<'a>(&self, items: &'a [u32]) -> &'a [u32] {
        &items[self.start..self.end]
    }
}

/// Sorts the stacks by their numbers. `ends` says where each thread's share ends.
pub(super) fn sort(items: &[u32], stacks: &mut [Stack], ends: &[usize]) {
    let compare = |a: &Stack, b: &Stack| a.of(items).cmp(b.of(items));
    if ends.len() > 1 && items.len() >= WORTH_THREADS {
        thread::scope(|scope| {
            let (mut rest, mut done) = (&mut *stacks, 0);
            for &end in ends {
                let (share, others) = rest.split_at_mut(end - done);
                (rest, done) = (others, end);
                scope.spawn(move || share.sort_unstable_by(compare));
            }
        });
        // The stable sort merges what is sorted already.
        stacks.sort_by(compare);
    } else {
        stacks.sort_unstable_by(compare);
    }
}

/// What the numbers in `items` mean: an item names an entry of `names`, and that one a frame.
pub(super) struct Lines<'a> {
    pub(super) frames: &'a SliceTable<u8>,
    pub(super) names: &'a [u32],
    pub(super) items: &'a [u32],
}

impl Lines<'_> {
    /// Writes sorted stacks as lines and adds up the counts of equal ones.
    pub(super) fn write<W: Write>(
        &self,
        stacks: &[Stack],
        threads: usize,
        mut writer: W,
    ) -> io::Result<()> {
        if threads == 1 || self.items.len() < WORTH_THREADS {
            self.text(stacks, &mut writer)?;
            return writer.flush();
        }
        // Several rounds, so that not all of the text is in memory at once.
        const ROUNDS: usize = 8;
        let size = stacks.len() / (threads * ROUNDS) + 1;
        let mut rest = stacks;
        while !rest.is_empty() {
            let pieces: Vec<&[Stack]> = (0..threads).map(|_| self.cut(&mut rest, size)).collect();
            let texts: Vec<io::Result<Vec<u8>>> = thread::scope(|scope| {
                let job = |piece| {
                    scope.spawn(move || {
                        let mut text = Vec::new();
                        self.text(piece, &mut text).map(|()| text)
                    })
                };
                let jobs: Vec<_> = pieces.into_iter().map(job).collect();
                jobs.into_iter()
                    .map(|job| job.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
                    .collect()
            });
            for text in texts {
                writer.write_all(&text?)?;
            }
        }
        writer.flush()
    }

    /// Takes about `size` stacks from the front of `rest`; equal stacks stay together.
    fn cut<'s>(&self, rest: &mut &'s [Stack], size: usize) -> &'s [Stack] {
        let mut end = size.min(rest.len());
        while 0 < end && end < rest.len() && self.equal(&rest[end - 1], &rest[end]) {
            end += 1;
        }
        let (piece, others) = rest.split_at(end);
        *rest = others;
        piece
    }

    fn equal(&self, a: &Stack, b: &Stack) -> bool {
        a.of(self.items) == b.of(self.items)
    }

    fn text<W: Write>(&self, stacks: &[Stack], writer: &mut W) -> io::Result<()> {
        let mut out = Vec::with_capacity(FLUSH * 2);
        let mut stacks = stacks.iter().peekable();
        while let Some(stack) = stacks.next() {
            let mut count = stack.count;
            while let Some(twin) = stacks.next_if(|next| self.equal(next, stack)) {
                count = count.wrapping_add(twin.count);
            }
            for (i, &item) in stack.of(self.items).iter().enumerate() {
                if i > 0 {
                    out.push(b';');
                }
                out.extend_from_slice(self.frames.get(self.names[item as usize]));
            }
            out.push(b' ');
            integer(&mut out, count);
            out.push(b'\n');
            if out.len() >= FLUSH {
                writer.write_all(&out)?;
                out.clear();
            }
        }
        writer.write_all(&out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threads_give_the_same_text() {
        let mut frames = SliceTable::new();
        for (at, name) in ["a", "b", "c", "d"].iter().enumerate() {
            frames.insert(at as u64, &[name.as_bytes()]);
        }
        let mut items = Vec::new();
        let mut stacks = Vec::new();
        while items.len() < WORTH_THREADS + 9 {
            // Many equal stacks, so that pieces would be cut between them.
            let (start, n) = (items.len(), items.len() / 9);
            items.extend((0..9).map(|depth| (n >> (depth % 5)) as u32 % 4));
            stacks.push(Stack { start, end: items.len(), count: n as u64 });
        }
        let lines = Lines { frames: &frames, names: &[0, 1, 2, 3], items: &items };
        let mut texts = [1, 2, 3, 8].map(|threads| {
            let len = stacks.len();
            let ends: Vec<usize> = (1..=threads).map(|n| len * n / threads).collect();
            stacks.sort_by_key(|stack| stack.start);
            sort(&items, &mut stacks, &ends);
            let mut text = Vec::new();
            lines.write(&stacks, threads, &mut text).unwrap();
            String::from_utf8(text).unwrap()
        });
        assert!(texts[0].lines().count() < stacks.len() / 10);
        assert!(texts[0].starts_with("a;a;a;a;a;a;a;a;a "));
        texts.rotate_left(1);
        let (one, others) = (&texts[3], &texts[..3]);
        assert!(others.iter().all(|text| text == one));
    }
}
