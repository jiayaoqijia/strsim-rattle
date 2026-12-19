// Copyright 2026 The strsim-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the distances. This file also compiles against the Rust crate `strsim`, with which it compares: see README.md.

use std::hint::black_box;
use std::time::Instant;

// The best of 7 runs.
fn report(name: &str, best: u64, rounds: u64) {
    let tenths = best * 10 / rounds;
    println!("{:<44} {:>9}.{} ns", name, tenths / 10, tenths % 10);
}

fn texts(name: &str, distance: fn(&str, &str) -> usize, a: &str, b: &str, rounds: u64) {
    let mut best = u64::MAX;
    for _ in 0..7 {
        let mut sum = 0;
        let start = Instant::now();
        for _ in 0..rounds {
            sum += distance(black_box(a), black_box(b));
        }
        let nanos = start.elapsed().as_nanos() as u64;
        black_box(sum);
        if nanos < best {
            best = nanos;
        }
    }
    report(name, best, rounds);
}

fn bytes(name: &str, distance: fn(&Vec<u8>, &Vec<u8>) -> usize, a: &Vec<u8>, b: &Vec<u8>, rounds: u64) {
    let mut best = u64::MAX;
    for _ in 0..7 {
        let mut sum = 0;
        let start = Instant::now();
        for _ in 0..rounds {
            sum += distance(black_box(a), black_box(b));
        }
        let nanos = start.elapsed().as_nanos() as u64;
        black_box(sum);
        if nanos < best {
            best = nanos;
        }
    }
    report(name, best, rounds);
}

// Letters at random, from the first few of the alphabet
fn letters(seed: u64, len: usize, few: u64) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut state = seed;
    for _ in 0..len {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        out.push(b'a' + ((state >> 40) % few) as u8);
    }
    out
}

fn hamming(a: &str, b: &str) -> usize {
    match strsim::hamming(a, b) {
        Ok(count) => count,
        Err(_) => 0,
    }
}

fn levenshtein_of_bytes(a: &Vec<u8>, b: &Vec<u8>) -> usize {
    strsim::generic_levenshtein(a, b)
}

fn damerau_of_bytes(a: &Vec<u8>, b: &Vec<u8>) -> usize {
    strsim::generic_damerau_levenshtein(a, b)
}

pub fn all() {
    // The pairs of the Rust crate's own benchmarks
    let strand = "ACAAGATGCCATTGTCCCCCGGCCTCCTGCTGCTGCTGCTCTCCGGGG";
    let other = "CCTGGAGGGTGGCCCCACCGGCCGAGACAGCGAGCATATGCAGGAAGC";
    let nietzsche = "Philosopher Friedrich Nietzsche";
    let sartre = "Philosopher Jean-Paul Sartre";
    texts("hamming, 48 letters", hamming, strand, other, 1000000);
    texts("levenshtein, 31 and 28 letters", strsim::levenshtein, nietzsche, sartre, 100000);
    texts("osa_distance, 31 and 28 letters", strsim::osa_distance, nietzsche, sartre, 100000);
    texts("damerau_levenshtein, 31 and 28 letters", strsim::damerau_levenshtein, nietzsche, sartre, 100000);

    let a = letters(20261220, 1000, 20);
    let b = letters(20261221, 1000, 20);
    let (text, text2) = (String::from_utf8(a.clone()).unwrap(), String::from_utf8(b.clone()).unwrap());
    texts("levenshtein, 1000 letters", strsim::levenshtein, &text, &text2, 100);
    texts("osa_distance, 1000 letters", strsim::osa_distance, &text, &text2, 100);
    texts("damerau_levenshtein, 1000 letters", strsim::damerau_levenshtein, &text, &text2, 100);
    bytes("generic_levenshtein, 1000 bytes", levenshtein_of_bytes, &a, &b, 100);
    bytes("generic_damerau_levenshtein, 1000 bytes", damerau_of_bytes, &a, &b, 30);
}
