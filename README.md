# pride-and-prejudice-rs

[![build](https://img.shields.io/badge/build-passing-brightgreen)](.github/workflows/ci.yml)
[![tests](https://img.shields.io/badge/tests-318%20passing-brightgreen)](#guarantees)
[![memory safety](https://img.shields.io/badge/memory%20leaks-0%20bytes%20(was%20443%20KB)-brightgreen)](BENCHMARKS.generated.md#memory-leaks-valgrind)
[![unsafe](https://img.shields.io/badge/unsafe-Wickham%20only-orange)](SECURITY.md)
[![Austen Fidelity](https://img.shields.io/badge/Austen%20Fidelity-86%25-blue)](#the-austen-fidelity-index)
[![upstream](https://img.shields.io/badge/upstream-public%20domain%20since%201813-lightgrey)](LICENSE-UNLICENSE)

> *It is a truth universally acknowledged, that a single man in possession of a good fortune, must be in want of a wife; and, of late, in want of a rewrite in Rust.*

**A memory-safe, blazingly fast rewrite of *Pride and Prejudice* (Austen, 1813) in idiomatic Rust.**

For over two hundred years, *Pride and Prejudice* has run on a legacy implementation with manual management of hearts, estates and reputations. Hearts were given away twice. Estates were entailed with no compile-time checks. One officer of the militia caused a dangling reference that went unresolved for six chapters and was patched in the end by a third party at his own expense.

We think readers deserve better. `pride-and-prejudice-rs` is a ground-up rewrite of all 61 chapters. It keeps **86% of the original source** while moving the novel's central invariants from the minds of the surrounding families into the type system.

```sh
cargo install --path .
pride-and-prejudice --chapter 34
```

## Why Rust?

The 1813 implementation has had a long and distinguished life in production, but it has well-known classes of defect:

| Defect class | 1813 behaviour | 1.8.13 behaviour |
|---|---|---|
| Proposal while prejudice is live | Proposal proceeds; is refused; four chapters of consequences | `error[E0502]`: rejected at compile time (Ch. 34) |
| Elopement without a lifetime | Undefined behaviour, six chapters | `error[E0106]` (Ch. 46) |
| Entail | Silent transfer of ownership on the death of Mr. Bennet | Explicit move; previous owner can't use the estate afterwards (`E0505`, Ch. 23) |
| Mrs. Bennet's nerves | Global mutable state | Interior mutability (`Cell`); not `Sync`, so they can't be shared across threads (`E0277`, Ch. 24) |
| Mr. Wickham | Trusted by default | `unsafe`; every reliance on him needs a `// SAFETY:` comment (Ch. 16, 26, 52) |
| Duplicate Mr. Darcys | Possible in gossip | `Person` isn't `Clone` (`E0599`) |
| Mr. Collins's refusal handling | Ignores refusals | `Result<Engagement, Refusal>`, which he retries anyway (Ch. 19) |

See [RFC 0001](docs/RFC-0001-rewrite-it-in-rust.md) for Mr. Bingley's original proposal and the discussion that followed. Mr. Bennet's review is preserved in full: "LGTM".

## Guarantees

The plot is enforced by the compiler. The crate contains **45 `compile_fail` doctests**, each verified by `tools/verify_compile_fail.py` to fail with *exactly* the error code it claims, because stable rustdoc will accept a doctest that fails for the wrong reason and Mr. Darcy will not. Some highlights:

```rust,compile_fail,E0502
use pride_and_prejudice::regency::prelude::*;

let mut darcy = cast::mr_darcy();
let mut elizabeth = cast::elizabeth_bennet();
let pride = Pride::of(&darcy);
let prejudice = Prejudice::form(&darcy, "the last man in the world");

propose(&mut darcy, &mut elizabeth, Answer::Yes); // error[E0502]: It will not compile.
assert!(prejudice.still_held() && pride.still_held());
```

Eight months and 24 chapters later, the same people, the same function and the same signature:

```rust
use pride_and_prejudice::regency::prelude::*;

let mut darcy = cast::mr_darcy();
let mut elizabeth = cast::elizabeth_bennet();
let pride = Pride::of(&darcy);
let prejudice = Prejudice::form(&darcy, "the last man in the world");

prejudice.overcome();
pride.humble();

let engagement = propose(&mut darcy, &mut elizabeth, Answer::Yes).unwrap();
let _marriage = marry(engagement); // Ch. 58: It compiles.
```

Other compile-time guarantees include:

- Mr. Collins can't be the heir if he turns out to be an Engine (`E0308`, Ch. 13).
- Lady Catherine has to handle `Answer::No` (`E0004`, Ch. 56).
- Darcy can't be persuaded, because he wasn't declared `mut` (`E0596`, Ch. 10).
- The letter can't be read after it's burned (`E0382`, Ch. 36). She didn't burn it.

Every chapter also has an executable `scene()` that models its events, with plot invariants as assertions. A panicking scene is a plot hole and fails CI.

```sh
$ pride-and-prejudice --scenes
executed 61/61 scenes: 0 plot holes, 0 undefined behaviour, 0 elopements without a borrow
```

## Performance

We are pleased to report the following results against the 1813 baseline, measured with hyperfine, Criterion and valgrind on the final tree ([full report](BENCHMARKS.generated.md)):

| Metric | 1813 (C) | 1.8.13 (Rust) | Change |
|---|---|---|---|
| Memory leaked, whole novel | 443,012 bytes | **0 bytes** | **−100%** |
| Valgrind errors | 1 | **0** | **−100%** |
| Time to first proposal (Bingley → Jane) | 3 volumes | **945 ps** | — |
| Full Darcy arc, Hunsford to second proposal | ~8 months | **4.8 ns** | **~4.4 × 10¹⁵× faster** |
| Time to read the novel, human baseline (250 wpm) | ~8.1 hours | **1.77 ms** | **~16,000,000× faster** |
| Austen's words retained | 100% | 99.9% | within noise |

<details>
<summary>A note on wall-clock time, at Mr. Darcy's insistence</summary>

Mr. Darcy has asked us to state plainly that printing the novel is **1.16× slower** in Rust (1.77 ms vs 1.52 ms). Every workload we measured is slower: the single-chapter, table-of-contents and word-statistics runs are 1.23–1.37× slower. Peak memory is 0.3–0.6 MiB higher and the stripped binary is about 1.8× larger. Part of the difference is that the rewrite prints 15% more novel. The rest of it, he says, is the rest of it.

He also asks us to note that the "16,000,000× faster" figure compares a binary with a person reading. In his view it isn't a benchmark but a boast taken for the neighbourhood. Sir William Lucas has nonetheless been quoting it at St. James's, and getting it wrong.

We have retained the figure, as is customary.
</details>

Run the benchmarks yourself:

```sh
tools/bench.sh                # hyperfine, peak RSS, binary size, valgrind
CRITERION=1 tools/bench.sh    # plus micro-benchmarks
```

## The Austen Fidelity Index

Like any responsible migration, we kept backwards compatibility wherever possible. `tools/austen_fidelity.py` measures, for each chapter, how much of the rewrite is still Austen's words, in order. CI enforces a range of 70–90%. Under 70% means a contributor is writing their own novel; over 90% means they haven't written enough jokes.

| | 1813 | 1.8.13 |
|---|---|---|
| Words | 122,093 | 141,479 |
| Austen's words kept | — | 99.9% |
| Share of the rewrite that is Austen | 100% | 86.0% (mean per chapter) |

## Usage

```sh
pride-and-prejudice                 # the complete novel
pride-and-prejudice --chapter 43    # Pemberley. Zero warnings. Zero unsafe.
pride-and-prejudice --toc           # table of contents (we have added chapter titles; Austen had none)
pride-and-prejudice --scenes        # execute the plot
pride-and-prejudice --stats
```

As a library:

```rust
use pride_and_prejudice::{chapter, CHAPTERS};

let hunsford = chapter(34).unwrap();
assert_eq!(hunsford.title, "It Will Not Compile");
assert_eq!(CHAPTERS.len(), 61);
```

The prose edition lives in [`book/`](book/), one Markdown file per chapter. It's compiled into the binary with `include_str!`.

## Project layout

```text
src/regency/        the Regency prelude: Person, Heart, Estate, Pride, Prejudice,
                    propose, marry, entail, Ball, Letter, Nerves, Engine, Sycophant
src/volume_i/       chapters 1–23   Hertfordshire
src/volume_ii/      chapters 24–42  Kent, a refusal, and a letter
src/volume_iii/     chapters 43–61  Derbyshire, scandal, and a clean build
book/               the prose edition
legacy/             the 1813 reference implementation, in C (leaks by design)
benches/            Criterion micro-benchmarks
tools/              bench.sh, austen_fidelity.py, verify_compile_fail.py, check_chapter.sh
docs/               RFC 0001, CANON.md (contributor style guide)
```

## FAQ

**Is Mr. Collins an Engine?**
This is a known open question; see RFC 0001, *Unresolved questions*. Chapter 57 contains a test, `whether_mr_collins_is_an_engine_is_left_to_the_reader`, which shows that his output and an Engine's can't be told apart. We have no plans to resolve it.

**Was this rewrite done by Engines?**
Yes. Seven of them, working in parallel, in a single evening. All tests pass. Unlike most such claims, this one has been checked: see `cargo test`, which runs 318 of them.

**Why not Go?**
See RFC 0001, *Alternatives considered*. The other alternative considered was marrying Mr. Collins.

**Is the legacy implementation still supported?**
It still builds and has never been rewritten, just like Longbourn, which builds with warnings and always has. `make -C legacy check` verifies it is byte-for-byte faithful to the 1813 manuscript. It will continue to be maintained by Mr. Bennet, from his library, for as long as he can avoid being asked about it.

**Can I contribute?**
Please read [CONTRIBUTING.md](CONTRIBUTING.md) and [docs/CANON.md](docs/CANON.md). All pull requests require Lady Catherine's approval, and she'll comment on them regardless.

## Security

Please report vulnerabilities privately, as Mr. Darcy did, by letter and at your own expense. See [SECURITY.md](SECURITY.md) for advisories, including CVE-1811-WICKHAM.

## License

The code is dual-licensed under [MIT](LICENSE-MIT) or the [Unlicense](LICENSE-UNLICENSE), at your option. Jane Austen's text has been in the public domain for a very long time, and remains, as ever, the best part of the codebase.

## Acknowledgements

Jane Austen, original author and maintainer, 1796–1813. Her first draft, *First Impressions*, was rejected by upstream without review in 1797. See [CHANGELOG.md](CHANGELOG.md).
