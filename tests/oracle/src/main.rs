// Copyright 2026 The strsim-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the distances of the Rust crate `strsim` 0.11.1.
//!
//! A line is `KIND ALPHABET SEED LENGTH OTHER EDITS DISTANCE`, with all numbers in base 10. The middle five name the
//! two texts (`texts.rs`). If `hamming` refuses them, the distance is 2 ^ 64 - 1. The kinds are:
//!
//! - `h`: `hamming`
//! - `l`: `levenshtein`
//! - `o`: `osa_distance`
//! - `d`: `damerau_levenshtein`
//! - `H`, `L`, `D`: `generic_hamming`, `generic_levenshtein` and `generic_damerau_levenshtein`, for lists of characters

#[path = "../../vector_test/src/texts.rs"]
mod texts;

use std::io::Write;

fn counted(result: strsim::HammingResult) -> u64 {
    result.map_or(u64::MAX, |count| count as u64)
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = texts::Random { state: 20261220 };

    // The lengths, and the number of edits, or 0 for two texts that have nothing to do with each other
    let mut cases: Vec<(usize, usize, usize)> = Vec::new();
    for len in 0..=12 {
        for other in 0..=12 {
            cases.push((len, other, 0));
        }
    }
    for len in 0..=40 {
        for edits in 1..=8 {
            cases.push((len, 0, edits));
        }
    }
    for _ in 0..700 {
        let len = (random.next() % 100) as usize;
        cases.push((len, (random.next() % 100) as usize, 0));
        cases.push((len, len, 0));
        cases.push((len, 0, 1 + (random.next() % 20) as usize));
    }
    cases.extend([(1000, 900, 0), (2000, 2000, 0), (1500, 0, 100), (0, 3000, 0), (3000, 0, 0), (1, 3000, 0)]);

    for (len, other, edits) in cases {
        for alphabet in 0..4 {
            let seed = random.next();
            let (one, two) = texts::pair(alphabet, seed, len, other, edits);
            let a: String = one.iter().collect();
            let b: String = two.iter().collect();
            let mut line = |kind: char, distance: u64| {
                writeln!(out, "{kind} {alphabet} {seed} {len} {other} {edits} {distance}").unwrap();
            };
            line('h', counted(strsim::hamming(&a, &b)));
            line('l', strsim::levenshtein(&a, &b) as u64);
            line('o', strsim::osa_distance(&a, &b) as u64);
            line('d', strsim::damerau_levenshtein(&a, &b) as u64);
            line('H', counted(strsim::generic_hamming(&one, &two)));
            line('L', strsim::generic_levenshtein(&one, &two) as u64);
            line('D', strsim::generic_damerau_levenshtein(&one, &two) as u64);
        }
    }
}
