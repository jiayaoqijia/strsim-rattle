# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `strsim`

Copyright (c) 2015 Danny Guo, 2016 Titus Wormer and 2018 Akash Kurdekar, under the
[MIT](licenses/strsim/LICENSE) license.

| Files | Follow |
|:--|:--|
| `strsim/src/lib.rt` | The interface of version 0.11.1, in its `src/lib.rs`: the names, the signatures, the error and its message, and what each function does |
| `strsim/src/rows.rt` | The idea of the same file: rows of the table that are updated in place, and for swaps the algorithm of Zhao and Sahni |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## The distances

`strsim/specs` writes down well-known definitions, and copies no text or code. They go back to V. I. Levenshtein,
*Binary codes capable of correcting deletions, insertions, and reversals* (1966), and F. J. Damerau, *A technique for
computer detection and correction of spelling errors* (1964). That swaps with insertions and deletions in between give
the least number of changes is a result of R. Lowrance and R. A. Wagner, *An extension of the string-to-string
correction problem* (1975). The proof here is our own.

The version with few rows is by C. Zhao and S. Sahni, *Linear space string correction algorithm using the
Damerau-Levenshtein distance* (2020).

## The Rust crate, built with Rattle

[vibed-and-tested/rust-on-rattle](https://github.com/vibed-and-tested/rust-on-rattle/tree/8ad378bc96b941671083a5199745f0a90546e1f8)
builds the unchanged crate with Rattle. Nothing here comes from there.

## The random numbers of the tests

`tests/vector_test/src/texts.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
