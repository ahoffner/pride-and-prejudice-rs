# Changelog

All notable changes to *Pride and Prejudice* are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html). Version numbers before 1.8.13 have been assigned retroactively by the maintainers; the author did not use them, and we regret the omission on her behalf.

## [Unreleased]

### Under discussion

- `no_std` support, for readers in the country.
- A 62nd chapter. Requested by L. Bennet. Not planned.

## [1.8.13] - 2026-12-20

The Netherfield Rewrite. A complete reimplementation of the novel in Rust, per [RFC 0001](docs/RFC-0001-rewrite-it-in-rust.md). The version number honours the year of the 1.0.0 release; it does not imply that there were 1.0.1 through 1.8.12, though in a sense there were, every time somebody read it.

See [`MIGRATION.md`](MIGRATION.md) for upgrade instructions.

### Added

- The Regency prelude (`regency::prelude`): `Person`, `Heart`, `Estate`, `Ball`, `Letter`, `Nerves`, `Pride`, `Prejudice`, `Engine`, `Sycophant`, `propose`, `marry`, `entail`, and the full `cast`.
- An executable `scene()` for each of the 61 chapters. Every plot invariant is asserted. A scene that panics is a plot hole and fails CI.
- `compile_fail` doctests for the things that cannot happen, including the first proposal (Chapter 34, `E0502`).
- A passing doctest for the second proposal (Chapter 58). It compiles.
- Chapter titles. The 1813 edition had none. We have improved on her, and we are sorry.
- `--scenes`: run every scene and report plot holes. (Zero.)
- The Austen Fidelity Index (`tools/austen_fidelity.py`), which fails any chapter that keeps less than 80 per cent of the original.
- Benchmarks against the legacy implementation (`tools/bench.sh`, `benches/regency.rs`). Results are published in `BENCHMARKS.generated.md` exactly as measured.
- Continuous integration, including an optional Miri job, which is the strictest chaperone in the county.
- The Rust in the prose. Netherfield is let to a single man of large fortune who has had everything rewritten in Rust; this turns out to bear on almost everything.

### Changed

- **BREAKING:** `propose` takes `&mut` to both parties. Proposals made while a `Prejudice` is held no longer compile.
- **BREAKING:** The entail is a move. Longbourn cannot be used after it passes to Mr. Collins.
- **BREAKING:** `Person` is no longer `Clone`. There is only one Mr. Darcy.
- **BREAKING:** Refusals are returned as `Err(Refusal)` and must be handled. Mr. Collins's retry loop has been removed.
- Mrs. Bennet's nerves now use interior mutability (`Cell`). Behaviour is unchanged; it is merely documented.
- Mr. Collins now implements `Sycophant`. Whether he also is an `Engine` is left open (see RFC 0001, Unresolved Questions).
- Longbourn is still written in C. This is intended.

### Deprecated

- Dancing more than twice with the same partner. Still possible; now counted.

### Removed

- Implicit trust in agreeable officers of the militia.

### Fixed

- Heart use-after-free: a heart can no longer be left attached to a gentleman who has removed to London. (Volume II, passim.)
- Unbounded dangling reference in Chapters 46–47 (an elopement without a lifetime). Now a compile error.
- 34 memory leaks in the whole-novel path, one per chapter that mentions Mr. Wickham. (The legacy implementation does not free those chapters; see `legacy/pride_and_prejudice.c`, `TODO(wickham): repay`.)

### Security

- Mitigated CVE-1811-WICKHAM (plausible actor with unaudited history obtains credit, trust, and Lydia). Every remaining point of trust in Mr. Wickham is now marked `unsafe` with a `// SAFETY:` justification. See [`SECURITY.md`](SECURITY.md).

### Known issues

- Benchmarks: see `BENCHMARKS.generated.md`. They are what they are.
- Is Mr. Collins an Engine? (Won't fix. Can't fix.)

## [1.0.1] - 1813 (autumn)

Second edition.

### Changed

- Reprinted. No functional changes. Demand exceeded supply, which the maintainers understand is the usual reason for a second edition and also the best one.

## [1.0.0] - 1813-01-28

*Pride and Prejudice.* First stable release. Three volumes, sixty-one chapters. Published anonymously, "by the author of *Sense and Sensibility*".

### Added

- Everything.

### Changed

- **BREAKING:** Renamed from *First Impressions* to *Pride and Prejudice*.
- Substantially revised during 1811–1812 from the 0.1.0 draft and, by the author's own account, considerably shortened. The rewrite has since lengthened it again (see the Austen Fidelity Index, length target 95–140%). We apologise to the author for this, too.

### Notes

- No version of the source for 0.1.0 survives. We have only the release.
- Reception was favourable. The maintainers are not aware of any regression reported against 1.0.0 in the two hundred years that followed, apart from the ones this rewrite fixes.

## [0.1.0] - 1797 — *First Impressions*

Initial draft, written 1796–97.

### Added

- Elizabeth, Darcy, and (we assume) most of the rest.

### Status

- **Rejected by upstream without review.** In November 1797 the author's father offered the manuscript to a London publisher, who declined it by return of post without having seen it.
- This remains the only time in the project's history that a pull request was closed unread. Lady Catherine has asked to be noted as approving of the decision, though she had not seen it either.

[Unreleased]: https://example.invalid/pride-and-prejudice-rs/compare/v1.8.13...HEAD
[1.8.13]: https://example.invalid/pride-and-prejudice-rs/compare/v1.0.1...v1.8.13
[1.0.1]: https://example.invalid/pride-and-prejudice-rs/compare/v1.0.0...v1.0.1
[1.0.0]: https://example.invalid/pride-and-prejudice-rs/compare/v0.1.0...v1.0.0
[0.1.0]: https://example.invalid/pride-and-prejudice-rs/releases/tag/v0.1.0
