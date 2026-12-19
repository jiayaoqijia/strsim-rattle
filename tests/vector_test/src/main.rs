// Copyright 2026 The strsim-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Computes the distances of the file named on the command line, which tests/oracle wrote. The first lines of
// tests/oracle/src/main.rs say how to read it.

mod texts;

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (u64, usize) {
    let mut i = from;
    let mut value: u64 = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as u64;
        i += 1;
    }
    (value, i + 1)
}

fn counted(result: strsim::HammingResult) -> u64 {
    match result {
        Ok(count) => count as u64,
        Err(strsim::StrSimError::DifferentLengthArgs) => u64::MAX,
    }
}

fn distance(kind: u8, one: &Vec<char>, two: &Vec<char>) -> u64 {
    let a: String = one.iter().copied().collect();
    let b: String = two.iter().copied().collect();
    match kind {
        b'h' => counted(strsim::hamming(&a, &b)),
        b'l' => strsim::levenshtein(&a, &b) as u64,
        b'o' => strsim::osa_distance(&a, &b) as u64,
        b'd' => strsim::damerau_levenshtein(&a, &b) as u64,
        b'H' => counted(strsim::generic_hamming(one, two)),
        b'L' => strsim::generic_levenshtein(one, two) as u64,
        _ => strsim::generic_damerau_levenshtein(one, two) as u64,
    }
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let kind = data[from];
        let (alphabet, next) = number(&data, from + 2);
        let (seed, next) = number(&data, next);
        let (len, next) = number(&data, next);
        let (other, next) = number(&data, next);
        let (edits, next) = number(&data, next);
        let (expected, next) = number(&data, next);
        let (one, two) = texts::pair(alphabet, seed, len as usize, other as usize, edits as usize);
        if distance(kind, &one, &two) == expected {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case at byte {}", from);
        }
        from = next;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
