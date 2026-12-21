---
name: Bug report (plot hole)
about: A scene panics, a doctest fails, or a character behaves out of character
title: "[plot hole] "
labels: bug, plot-hole
assignees: ''
---

<!--
Before filing, please confirm that the behaviour you are reporting is not
present in the 1813 edition. If it is (for example, Mr. Collins's letter is
too long, or Lydia), it is upstream behaviour and will be closed as
"working as Austen intended".
-->

**Chapter(s) affected**

Volume ___, Chapter ___

**What happened**

<!-- e.g. "`propose` returned `Ok` in Chapter 34." This is a critical bug. -->

**What should have happened**

<!-- Cite the 1813 edition where possible. Page references are welcome. -->

**Reproduction**

```sh
cargo run --release -- --chapter N
cargo test --doc
```

```text
paste the output here
```

**Is this a regression from the 1813 edition?**

- [ ] Yes: the legacy implementation (`legacy/build/pride_and_prejudice`) behaves correctly
- [ ] No: the legacy implementation has the same problem (please say so; we will be insufferable about it)
- [ ] The legacy implementation leaked memory before it got that far

**Is anyone in this bug an Engine?**

- [ ] No
- [ ] Yes
- [ ] Mr. Collins is involved, and I cannot tell

**Environment**

- `rustc --version`:
- OS:
- County:

**Checklist**

- [ ] I have searched existing issues, including closed ones and the ones Lady Catherine locked
- [ ] I have read [`docs/CANON.md`](../../docs/CANON.md)
- [ ] This is not a security issue. (Anything involving Mr. Wickham is a security issue. See [`SECURITY.md`](../../SECURITY.md).)
