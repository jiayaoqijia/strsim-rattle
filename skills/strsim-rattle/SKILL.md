---
name: strsim-rattle
description: "Use strsim-rattle, proved edit distances for Rattle: Hamming, Levenshtein, optimal string alignment and Damerau-Levenshtein. Use when Rattle code (.rt files) compares texts or lists that may differ a little, such as for spelling suggestions, \"did you mean\" messages or fuzzy search, when porting Rust code that uses the `strsim` crate, or when a proof has to say what an edit distance is."
license: GPL-3.0-only
---

# strsim-rattle

Edit distances between two texts or two lists. Their contracts are proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `strsim-rattle`. If there is none, clone `https://github.com/jiayaoqijia/strsim-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "strsim_rattle")
   local_path_override(module_name = "strsim_rattle", path = "../strsim-rattle")
   ```

3. Add `"@strsim_rattle//strsim"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use strsim::StrSimError;

strsim::levenshtein("kitten", "sitting")             // 3: insert, delete or replace a character
strsim::osa_distance("ab", "bca")                    // 3: also swap two neighbours, then leave them alone
strsim::damerau_levenshtein("ab", "bca")             // 2: also swap two neighbours, at any time
strsim::hamming("hamming", "hammers")                // Ok(3): the places that differ
strsim::hamming("a", "ab")                           // Err(StrSimError::DifferentLengthArgs)

strsim::generic_levenshtein(&[1, 2, 3], &[1, 3])     // 1: slices of any type with PartialEq
```

- **For typing errors** take `osa_distance` or `damerau_levenshtein`. With `levenshtein`, two swapped letters count as
  two errors.
- **A character is a `char`**, so "é" may be one or two, depending on how it was typed.
- **Limit the length of texts that others send.** The time grows with the product of the two lengths: two texts of 1,000
  letters take a millisecond or more.
- **Not here**: the floating-point similarities, such as `jaro_winkler`, `normalized_levenshtein` and `sorensen_dice`.
- **The generic functions take slices**, and not iterators as in the Rust crate.

## Prove with it

`Rattle.strsim.specs` has the definitions, on lists. `same` is the elements' `==`, which is `eqb` of `native.Bool` for
characters.

| Word | Meaning |
|:--|:--|
| `characters bytes` | The characters of a text, as a list of numbers |
| `levenshtein same xs ys`, `osa same xs ys` | The distances, as recursions |
| `hamming same error xs ys` | `Ok` with the number of places that differ, or `Err error` |
| `Least P n` | `n` is the least number with the property `P` |
| `Script same Anything xs ys n` | `xs` can become `ys` part by part at the cost `n`. `Least` of this is the Damerau–Levenshtein distance |

| After | The fact is |
|:--|:--|
| `let d = strsim::levenshtein(a, b)` | `known.levenshtein-d.ensures.value : result ≡ levenshtein eqb (characters a.now) (characters b.now)` |
| `let d = strsim::generic_levenshtein(a, b)` | The same with `T-PartialEq.eq`, `a.now` and `b.now` |
| `let d = strsim::damerau_levenshtein(a, b)` | `known.damerau_levenshtein-d.ensures.value : Least (Script eqb Anything (characters a.now) (characters b.now)) result` |

`levenshtein` and `osa` are shut. Add `unfolding levenshtein` to a proof that has to compute with them.

`Rattle.strsim.specs.Lemmas` has the laws that callers need. `equal` says that `same x y ≡ true` gives `x ≡ y`, and
`reflexive` that `same x x ≡ true`:

| Lemma | Says |
|:--|:--|
| `lev_least same equal reflexive xs ys` | The Levenshtein distance is the least `n` with `Edits xs ys n`, which are `n` single changes in a row |
| `swaps_least same equal reflexive xs ys n` | The same for Damerau–Levenshtein, with `Changes EditOrExchange xs ys` |
| `osa_least same xs ys` | `osa` is the least cost of a script whose swaps have nothing in between |

[`example/src/main.rt`](../../example/src/main.rt) finds the closest of some names. Its invariant compares distances as
numbers, so the proof needs no law at all.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
