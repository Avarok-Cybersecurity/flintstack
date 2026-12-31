//! A set of slices that hands out dense indexes: the interner behind frames and stacks.

/// Each distinct slice gets the next index, starting at 0. The caller supplies the hash.
pub(crate) struct SliceTable<T> {
    items: Vec<T>,
    entries: Vec<Entry>,
    /// Open addressing with linear probing; `EMPTY` or an index into `entries`.
    slots: Vec<u32>,
}

struct Entry {
    hash: u64,
    start: usize,
    len: usize,
}

const EMPTY: u32 = u32::MAX;
const FIRST_SLOTS: usize = 64;

impl<T: Copy + Eq> SliceTable<T> {
    pub(crate) fn new() -> Self {
        Self { items: Vec::new(), entries: Vec::new(), slots: vec![EMPTY; FIRST_SLOTS] }
    }

    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    pub(crate) fn get(&self, index: u32) -> &[T] {
        let e = &self.entries[index as usize];
        &self.items[e.start..e.start + e.len]
    }

    /// The index of the concatenation of `parts`.
    pub(crate) fn find(&self, hash: u64, parts: &[&[T]]) -> Option<u32> {
        self.slot(hash, parts).ok()
    }

    /// Finds or adds the concatenation of `parts`. Returns its index and whether it is new.
    pub(crate) fn insert(&mut self, hash: u64, parts: &[&[T]]) -> (u32, bool) {
        let at = match self.slot(hash, parts) {
            Ok(index) => return (index, false),
            Err(at) => at,
        };
        let index = u32::try_from(self.entries.len()).ok().filter(|&i| i != EMPTY);
        let index = index.expect("fewer than 2^32 - 1 distinct entries");
        let start = self.items.len();
        for part in parts {
            self.items.extend_from_slice(part);
        }
        self.entries.push(Entry { hash, start, len: self.items.len() - start });
        self.slots[at] = index;
        if self.entries.len() * 2 > self.slots.len() {
            self.grow();
        }
        (index, true)
    }

    /// The index of an entry, or the free slot where it belongs.
    fn slot(&self, hash: u64, parts: &[&[T]]) -> Result<u32, usize> {
        let len = parts.iter().map(|p| p.len()).sum();
        let mask = self.slots.len() - 1;
        let mut at = hash as usize & mask;
        loop {
            let index = self.slots[at];
            if index == EMPTY {
                return Err(at);
            }
            let e = &self.entries[index as usize];
            if e.hash == hash && e.len == len && self.is_concat(e.start, parts) {
                return Ok(index);
            }
            at = (at + 1) & mask;
        }
    }

    fn is_concat(&self, mut start: usize, parts: &[&[T]]) -> bool {
        parts.iter().all(|part| {
            let same = self.items[start..start + part.len()] == **part;
            start += part.len();
            same
        })
    }

    fn grow(&mut self) {
        let mask = self.slots.len() * 2 - 1;
        self.slots = vec![EMPTY; mask + 1];
        for (index, e) in self.entries.iter().enumerate() {
            let mut at = e.hash as usize & mask;
            while self.slots[at] != EMPTY {
                at = (at + 1) & mask;
            }
            self.slots[at] = index as u32;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indexes_are_dense_and_stable_even_when_every_hash_collides() {
        let mut table = SliceTable::new();
        let names: Vec<String> = (0..500).map(|i| format!("frame{i}")).collect();
        for (i, name) in names.iter().enumerate() {
            let (head, tail) = name.as_bytes().split_at(3);
            assert_eq!(table.insert(7, &[head, tail]), (i as u32, true));
        }
        for (i, name) in names.iter().enumerate() {
            assert_eq!(table.insert(7, &[name.as_bytes()]), (i as u32, false));
            assert_eq!(table.find(7, &[name.as_bytes()]), Some(i as u32));
            assert_eq!(table.get(i as u32), name.as_bytes());
        }
        assert_eq!(table.find(7, &[b"other"]), None);
        assert_eq!(table.len(), 500);
    }
}
