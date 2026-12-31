//! Changes known inputs at random, and makes a failing one small.

use flintstack_gen::Rng;

/// A golden input with a few lines and words changed.
pub fn mutate(rng: &mut Rng, seeds: &[Vec<u8>], words: &[&str]) -> Vec<u8> {
    let text = String::from_utf8_lossy(&seeds[rng.below(seeds.len())]).into_owned();
    let mut lines: Vec<String> = text.split_inclusive('\n').map(str::to_string).collect();
    for _ in 0..rng.below(6) {
        change(rng, &mut lines, seeds, words);
    }
    let mut bytes = lines.concat().into_bytes();
    if rng.below(40) == 0 && !bytes.is_empty() {
        let at = rng.below(bytes.len());
        bytes[at] = 0xff;
    }
    bytes
}

fn change(rng: &mut Rng, lines: &mut Vec<String>, seeds: &[Vec<u8>], words: &[&str]) {
    if lines.is_empty() {
        lines.push(words[rng.below(words.len())].to_string());
        return;
    }
    let at = rng.below(lines.len());
    match rng.below(8) {
        0 => {
            lines.remove(at);
        }
        1 => {
            let copy = lines[at].clone();
            lines.insert(rng.below(lines.len() + 1), copy);
        }
        2 => {
            let other = rng.below(lines.len());
            lines.swap(at, other);
        }
        3 => {
            let seed = String::from_utf8_lossy(&seeds[rng.below(seeds.len())]).into_owned();
            let others: Vec<&str> = seed.split_inclusive('\n').collect();
            if !others.is_empty() {
                lines.insert(at, others[rng.below(others.len())].to_string());
            }
        }
        4 | 5 => {
            let line = &mut lines[at];
            let place = boundary(rng, line);
            line.insert_str(place, words[rng.below(words.len())]);
        }
        _ => {
            let line = &mut lines[at];
            let (a, b) = (boundary(rng, line), boundary(rng, line));
            let (from, to) = (a.min(b), a.max(b).min(a.min(b) + 6));
            if line.is_char_boundary(to) {
                line.replace_range(
                    from..to,
                    if rng.below(2) == 0 { "" } else { words[rng.below(words.len())] },
                );
            }
        }
    }
}

fn boundary(rng: &mut Rng, line: &str) -> usize {
    let places: Vec<usize> = line.char_indices().map(|(at, _)| at).collect();
    if places.is_empty() {
        0
    } else {
        places[rng.below(places.len())]
    }
}

/// Removes ever smaller pieces for as long as the input still fails.
pub fn shrink(input: &[u8], fails: impl Fn(&[u8]) -> bool) -> Vec<u8> {
    let mut best = input.to_vec();
    let mut size = best.len() / 2 + 1;
    loop {
        let mut at = 0;
        let mut smaller = false;
        while at < best.len() {
            let mut next = best.clone();
            next.drain(at..(at + size).min(best.len()));
            if fails(&next) {
                best = next;
                smaller = true;
            } else {
                at += size;
            }
        }
        if size > 1 {
            size = size.div_ceil(2);
        } else if !smaller {
            return best;
        }
    }
}
