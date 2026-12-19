// Copyright 2026 The strsim-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The two texts that a line of the test file names. tests/oracle compiles this file too.

/// SplitMix64, by Sebastiano Vigna (public domain).
pub struct Random {
    pub state: u64,
}

impl Random {
    pub fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, limit: usize) -> usize {
        (self.next() % limit as u64) as usize
    }
}

// One character of an alphabet, so that the texts share many. The last one has characters of 1 to 4 bytes.
fn character(alphabet: u64, random: &mut Random) -> char {
    match alphabet {
        0 => ['a', 'b'][random.below(2)],
        1 => ['a', 'b', 'c', 'd'][random.below(4)],
        2 => (32 + random.below(95) as u8) as char,
        _ => ['a', 'z', '\u{7f}', '\u{80}', 'é', '\u{7ff}', '香', '\u{ffff}', '\u{10000}', '😀', '\u{10ffff}']
            [random.below(11)],
    }
}

fn fresh(alphabet: u64, len: usize, random: &mut Random) -> Vec<char> {
    let mut out: Vec<char> = Vec::new();
    for _ in 0..len {
        out.push(character(alphabet, random));
    }
    out
}

/// A text of `len` characters, and another. If `edits` is 0, that one has `other` characters and is random too.
/// Otherwise it is the first one after that many edits, each of which deletes, inserts, replaces or swaps.
pub fn pair(alphabet: u64, seed: u64, len: usize, other: usize, edits: usize) -> (Vec<char>, Vec<char>) {
    let mut random = Random { state: seed };
    let one = fresh(alphabet, len, &mut random);
    if edits == 0 {
        let two = fresh(alphabet, other, &mut random);
        return (one, two);
    }
    let mut two = one.clone();
    for _ in 0..edits {
        let at = random.below(two.len() + 1);
        match random.below(4) {
            0 if at < two.len() => {
                two.remove(at);
            }
            1 if at < two.len() => two[at] = character(alphabet, &mut random),
            2 if at + 1 < two.len() => two.swap(at, at + 1),
            _ => two.insert(at, character(alphabet, &mut random)),
        }
    }
    (one, two)
}
