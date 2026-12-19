<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">strsim-rattle</h1>

<p align="center">
  <strong>Edit distances between texts and lists, proved correct</strong> <br /> The integer distances of the Rust crate
  <a href="https://github.com/rapidfuzz/strsim-rs"><code>strsim</code></a>, rewritten in <a
  href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen"
  alt="proofs: machine-checked" /></a> <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe:
  none" /> <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" /> <a href="#tests"><img
  src="https://img.shields.io/badge/tested%20against%20strsim%200.11.1-72%2C884%20cases-blue" alt="tested against strsim
  0.11.1: 72,884 cases" /></a> <a href="#security"><img
  src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img
  src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496"
  /></a> <a href="https://github.com/rapidfuzz/strsim-rs"><img
  src="https://img.shields.io/badge/port%20of-strsim-dea584?logo=rust&amp;logoColor=white" alt="port of: strsim" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform:
  x86-64 Linux" /> <a href="#use-it-with-an-ai-model"><img
  src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included"
  /></a> <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white"
  alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

An edit distance counts the changes that turn one text into another. Spell checkers use it, and so do command lines that
ask "did you mean". The definition tries every way to change the text, which takes too long for more than a few letters.
Fast code keeps a row or two of a table instead and updates them in place, where a wrong corner or an old number shows
up for a few texts only. Here a proof connects the two, for every text there is.

```rust
assert!(strsim::levenshtein("kitten", "sitting") == 3);
assert!(strsim::osa_distance("ab", "bca") == 3);
assert!(strsim::damerau_levenshtein("ab", "bca") == 2);
```

| Claim | Basis |
|:--|:--|
| `levenshtein` gives the least number of characters to insert, delete or replace | **Proved**, for every two texts |
| `damerau_levenshtein` gives the least number if neighbours may also swap places | **Proved**, for every two texts |
| All functions give the same results as the Rust crate, in 72,884 cases | **Tested** |
| From about the same speed as the Rust crate to 4 times as fast, except for `hamming`, which is up to 11% slower | **Measured**, on one machine |

**Related work.**
[vibed-and-tested/rust-on-rattle](https://github.com/vibed-and-tested/rust-on-rattle/tree/8ad378bc96b941671083a5199745f0a90546e1f8)
builds the Rust crate itself, unchanged, with Rattle. That proves that a program which calls it is memory safe, and its
page says that it proves nothing about the results. Here the results are what is proved, for code that was written anew.

## Features

- **Proved from the definition**, for texts and for lists of any type with `==`.
- **The real Damerau–Levenshtein distance**, where elements may be inserted between two that have swapped places, and
  not only the simpler `osa_distance`.
- **Little memory**: a row for Levenshtein, two for `osa_distance` and four for Damerau–Levenshtein, also for lists. The
  Rust crate keeps the whole table for lists there.
- **Only `PartialEq` is needed** for lists. The Rust crate also asks for `Eq`, `Hash` and `Clone` for
  Damerau–Levenshtein.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/strsim-rattle.git
cd strsim-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/strsim.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/strsim.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a minute more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "strsim_rattle")
local_path_override(module_name = "strsim_rattle", path = "../strsim-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@strsim_rattle//strsim",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contract of `levenshtein` is
the recursion of the textbooks, from [`strsim/specs/Distances.antt`](strsim/specs/Distances.antt). `same` is `==`, and
`cost x y` is 0 for two elements that are the same and 1 otherwise:

```
levenshtein [] ys = length ys
levenshtein (x ∷ xs) [] = suc (length xs)
levenshtein (x ∷ xs) (y ∷ ys) =
    min (cost x y + levenshtein xs ys) (min (1 + levenshtein xs (y ∷ ys)) (1 + levenshtein (x ∷ xs) ys))
```

You don't have to trust the recursion either. [`strsim/specs/Edits.antt`](strsim/specs/Edits.antt) says in 10 lines what
a change to a list is: one element is inserted, deleted or replaced at any place. A proof shows that the recursion gives
the least number of changes in a row that turn one list into the other, if `==` means that two elements are equal. It
shows the same for `damerau_levenshtein`, with the exchange of two neighbours as a fourth change.

```mermaid
flowchart LR
    src["<b>strsim/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>strsim/specs</b><br/>the distances, as a textbook has them"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>strsim/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `hamming`, `generic_hamming` | The number of places where the two differ, or the error if their lengths differ |
| `levenshtein`, `generic_levenshtein` | The textbook recursion, which is the least number of elements to insert, delete or replace |
| `osa_distance` | The textbook recursion that may also swap the first two elements, after which nothing else happens to them |
| `damerau_levenshtein`, `generic_damerau_levenshtein` | The least cost of a script of parts, which is the least number of changes if neighbours may swap places at any time |
| `Display for StrSimError` | It writes the message of the Rust crate |

For a text, the elements are its characters, which Rattle's library defines from the bytes. All functions end, and none
panics. The laws for callers are in [`strsim/specs/Lemmas.antt`](strsim/specs/Lemmas.antt): `lev_least` and
`swaps_least` are the two about the least number of changes.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`strsim/src/lib.rt`](strsim/src/lib.rt), and the definitions above.
  The proof checker also computes [known distances](strsim/proofs/Examples.antt) from them.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 209 | 156 | 2,039 |

That is about ten lines of proof for each line of code. About half of them are about the distances alone: that the
last elements may be taken off as well as the first ones, that a swap needs only the last partner of an element, and
that one change to a text never saves more than one step.

## Design

**One row.** The entry for the first `i` elements of one list and the first `j` of the other is made from three others.
One is to its left, and two are in the row above. So one row is enough, and each new entry takes the place of the old
one:

```mermaid
flowchart LR
    corner["<b>corner</b><br/>one less of both"] -- "+ 0 if the two are the same,<br/>or + 1" --> min(("min"))
    above["<b>above</b><br/>one less of a"] -- "+ 1, a deletion" --> min
    left["<b>left</b><br/>one less of b"] -- "+ 1, an insertion" --> min
    far["<b>rest</b><br/>before both partners"] -. "+ 1 for the swap, and 1 for<br/>each element in between" .-> min
    min --> new["<b>the new entry</b><br/>written over above"]
    new -- "is left of the next one" --> left
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef extra fill:#fff3bf,stroke:#e67700,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class corner,above,left step
    class far extra
    class new done
```

**Swaps.** The dashed arrow is for Damerau–Levenshtein. If `x` and `y` are the two last elements, then `x` may have
swapped places with an earlier element that is the same as `y`, and `y` with one that is the same as `x`. It is enough
to look at the last one of each, and only if one of them is a direct neighbour. This idea is by Chunchun Zhao and Sartaj
Sahni, and it needs the distances of two rows only, with two more for each element's last partner. The Rust crate does
this for texts, and finds the partners with a hash map. Here a row has them, so the elements need no hash.

**Texts.** A function for texts first gathers the characters, with 4 bytes for each. `hamming` doesn't need to.

## API

| Part | Available |
|:--|:--|
| For texts | `hamming`, `levenshtein`, `osa_distance`, `damerau_levenshtein` |
| For slices of any type with `PartialEq` | `generic_hamming`, `generic_levenshtein`, `generic_damerau_levenshtein` |
| Types | `StrSimError`, with `Display`, `Error`, `Debug`, `PartialEq`, `Clone` and `Copy`, and `HammingResult` |

### What is missing

- The similarities with floating-point numbers: `jaro`, `jaro_winkler`, their generic forms, `normalized_levenshtein`,
  `normalized_damerau_levenshtein` and `sorensen_dice`.
- The generic functions take slices. In the Rust crate, `generic_hamming` and `generic_levenshtein` take anything that
  gives an iterator, and the two may have different types of elements. Rattle's `PartialEq` compares values of one type.

A list of 2 ^ 63 elements or more is possible only if they have no size, such as `()`. The program ends then, with a
message about memory, since the distance plus one might not fit a `usize`.

## Use it with an AI model

[`skills/strsim-rattle`](skills/strsim-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/strsim-rattle
/plugin install strsim-rattle@strsim-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/strsim-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> When a subcommand is unknown, suggest the closest one, and prove that none of the others is closer.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`strsim/src`](strsim/src) | The code, with its contracts |
| [`strsim/specs`](strsim/specs) | The definitions of the distances, and laws for callers |
| [`strsim/proofs`](strsim/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes 72,884 distances, and compares each with that of the Rust crate 0.11.1. The seven functions
have a seventh each. The texts have up to 3,000 characters, and come from four alphabets, with two letters in the
smallest and with characters of one to four bytes in the largest. Some pairs are random, and others are a few edits
apart. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Eighteen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `hamming` gives a count for texts of different lengths
- `hamming` counts the places that are the same
- `generic_hamming` skips the first place
- the first row starts at 0
- `levenshtein` never inserts
- `levenshtein` takes the wrong corner
- `levenshtein` compares a text with itself
- `osa_distance` checks one of the two elements twice
- a swap costs nothing in `osa_distance`
- `osa_distance` doesn't exchange its rows
- `osa_distance` leaves swaps out
- `damerau_levenshtein` remembers the place before the partner
- it keeps the distance of the wrong neighbour
- it takes any partner for a neighbour
- a swap costs one too little there
- `generic_damerau_levenshtein` allows only what `osa_distance` does
- lists that are too long aren't refused
- the error has another message

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

The lower the better. `Rust` is `strsim` 0.11.1, compiled by rustc 1.97 with LTO, and in the last column also with
`-C target-feature=+avx2`, since Rattle always uses AVX2.

| Function | This crate | Rust, as it comes | Rust with AVX2 |
|:--|--:|--:|--:|
| `hamming`, 48 letters | 115 ns | 112 ns | **103 ns** |
| `levenshtein`, 31 and 28 letters | 1.66 µs | 1.64 µs | **1.64 µs** |
| `osa_distance`, 31 and 28 letters | **2.26 µs** | 3.31 µs | 3.15 µs |
| `damerau_levenshtein`, 31 and 28 letters | **2.77 µs** | 4.44 µs | 4.25 µs |
| `levenshtein`, 1,000 letters | **1.41 ms** | 1.81 ms | 1.81 ms |
| `osa_distance`, 1,000 letters | **2.18 ms** | 6.06 ms | 5.79 ms |
| `damerau_levenshtein`, 1,000 letters | **4.47 ms** | 4.87 ms | 4.68 ms |
| `generic_levenshtein`, 1,000 bytes | **1.41 ms** | 2.65 ms | 2.66 ms |
| `generic_damerau_levenshtein`, 1,000 bytes | **4.30 ms** | 19.1 ms | 19.2 ms |

These are the best of 35 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
`hamming` is slower here. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Which distance do I want?

For typing errors, `osa_distance` or `damerau_levenshtein`, since two swapped letters count as one error there. The
second is a real distance: the way from `a` to `c` is never longer than the one through `b`. `osa_distance` breaks that
rule: "ca" to "ac" is 1 and "ac" to "abc" is 1, but "ca" to "abc" is 3.

### What is a character?

A Unicode scalar value, as a `char` in Rust. So "é" counts as one or as two, depending on how it was typed.

### Can I call it with text from anyone?

Limit the length first. The time grows with the product of the two lengths, as in the Rust crate: two texts of 1,000
letters take a millisecond or more, and two of 100,000 take some ten thousand times as long.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `strsim` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //strsim:strsim.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/strsim-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

[RustSec](https://rustsec.org) lists no advisory for the Rust crate.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

strsim-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`strsim`](https://github.com/rapidfuzz/strsim-rs), copyright (c) 2015 Danny Guo, 2016 Titus
Wormer and 2018 Akash Kurdekar, which is under the MIT license. Its authors have no part in this port.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
