# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each function gives the distance that its contract names.** This holds for every two texts, and for lists of any type
with `==`. The contracts are in [`strsim/src/lib.rt`](strsim/src/lib.rt). The Hamming, Levenshtein and optimal string
alignment distances are recursions in [`strsim/specs/Distances.antt`](strsim/specs/Distances.antt), as in a textbook.

**The Damerau–Levenshtein distance has no short recursion**, so its contract speaks of scripts, in
[`strsim/specs/Scripts.antt`](strsim/specs/Scripts.antt). A script cuts both lists into parts, and each part is kept or
replaced, deleted, inserted, or swapped with deletions and insertions in between. The result is the least cost of one.

**Both are the least number of changes.** [`strsim/specs/Edits.antt`](strsim/specs/Edits.antt) defines one change to a
list, at any place, and many in a row. Two theorems say what the distances have to do with that:

| Theorem | Says |
|:--|:--|
| `lev_least` in [`Paths.antt`](strsim/specs/Lemmas/Paths.antt) | `levenshtein` is the least number of insertions, deletions and replacements in a row |
| `swaps_least` in [`Swapping.antt`](strsim/specs/Lemmas/Swapping.antt) | The least cost of a script is the least number of those and of exchanges of neighbours in a row |

They need that `==` is true for equal elements, and only for them. That holds for characters and bytes. The contracts
themselves hold for any `==`, whatever it does.

**They never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved. The time grows with the product of the two lengths |
| Does it behave as the Rust crate does? | 72,884 cases give the same results. The contracts say nothing of the crate |
| Is `osa_distance` a least number of changes? | It's the least cost of a script whose swaps have nothing in between, `osa_least`. Nothing is said about changes in a row |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

A list of 2 ^ 63 elements or more has to have elements without a size. The functions then ask for that much memory on
purpose, which ends the program, because the distance plus one might not fit a `usize`. The theorem allows that too.

## What the proofs rest on

- **The definitions of the distances**, and of a character. [`strsim/proofs/Examples.antt`](strsim/proofs/Examples.antt)
  has known distances that the proof checker computes from the recursions.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library, such as
  that of `chars`.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check was with Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
