//! A seeded hash for short byte and integer slices: one folded multiplication per eight bytes.

use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;

use super::word;

const K: u64 = 0x9e37_79b9_7f4a_7c15;

fn mix(a: u64, b: u64) -> u64 {
    let product = u128::from(a) * u128::from(b);
    (product as u64) ^ ((product >> 64) as u64)
}

/// Hashing state. The seed is drawn per process, so an input cannot be built to collide.
#[derive(Clone, Copy)]
pub(crate) struct Seed(u64);

impl Seed {
    pub(crate) fn random() -> Self {
        Self(RandomState::new().hash_one(K) | 1)
    }

    pub(crate) fn bytes(self, bytes: &[u8]) -> u64 {
        let mut hash = self.0 ^ bytes.len() as u64;
        // Long texts: two independent products of sixteen bytes each.
        let mut blocks = bytes.chunks_exact(32);
        if bytes.len() >= 32 {
            // A key from the seed: with a known one, a text could make a factor zero.
            let key = mix(self.0, K);
            let mut other = hash ^ K;
            for b in &mut blocks {
                hash = mix(hash ^ word(&b[..8]), key ^ word(&b[8..16]));
                other = mix(other ^ word(&b[16..24]), key ^ word(&b[24..]));
            }
            hash = mix(hash ^ self.0, other ^ key);
        }
        let mut words = blocks.remainder().chunks_exact(8);
        for w in &mut words {
            hash = mix(hash ^ word(w), K);
        }
        mix(hash ^ word(words.remainder()), K ^ self.0)
    }

    pub(crate) fn ids(self, ids: &[u32]) -> u64 {
        let mut hash = self.0 ^ ids.len() as u64;
        let mut pairs = ids.chunks_exact(2);
        for p in &mut pairs {
            hash = mix(hash ^ (u64::from(p[0]) | u64::from(p[1]) << 32), K);
        }
        let last = pairs.remainder().first().map_or(0, |&id| u64::from(id));
        mix(hash ^ last, K ^ self.0)
    }

    pub(crate) fn id(self, id: u64) -> u64 {
        mix(id ^ self.0, K)
    }

    pub(crate) fn combine(self, a: u64, b: u64) -> u64 {
        mix(a ^ self.0, b ^ K)
    }
}
