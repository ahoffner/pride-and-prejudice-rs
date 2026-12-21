# Contributing to pride_and_prejudice

Thank you for your interest in the Netherfield Rewrite. Contributions are welcome from anyone of good character, whatever their fortune, their stack, or their connexions in trade.

## Before you begin

1. **Read [`docs/CANON.md`](docs/CANON.md) in full.** It is the style guide, and it is binding. It covers the voice, the cast, the running jokes, the code conventions, and the Austen Fidelity Index. Pull requests that have not read it are easy to recognise and are recognised.
2. Read `book/chapter_01.md` and `src/volume_i/chapter_01.rs`. They are the reference implementation.
3. Read [RFC 0001](docs/RFC-0001-rewrite-it-in-rust.md), including the discussion, so that you understand which arguments have already been had.

## Claiming a chapter

Chapters are ported one at a time, by a named contributor, by hand. Open an issue titled `Port chapter N` and wait for a maintainer to assign it. Please do not claim more chapters than you can port before the next ball.

You own the files for your chapter, and only those:

- `book/chapter_NN.md`
- `src/volume_*/chapter_NN.rs`

The Regency prelude (`src/regency/`) is frozen. If you need a type it does not have, define it locally in your chapter module and document it (`missing_docs` is on).

## Engines

You may use an Engine to help you. You must then review every line it produced, yourself, as though you had written it, because as far as this project is concerned you did.

Pull requests whose description consists of an Engine's report that "all tests pass" will be closed. Mr. Darcy will run the tests.

## Checking your work

```sh
tools/check_chapter.sh N    # tests, doctests, compile_fail, clippy, Austen Fidelity Index
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

Your pull request must:

- build with **zero warnings** and pass `clippy -D warnings`;
- execute its `scene()` without panicking (a panic is a plot hole);
- include at least one doctest, using the **exact** error code for any `compile_fail` (`compile_fail,E0502`, not merely `compile_fail`);
- keep the Austen Fidelity Index in range (Austen share 70–90%, retained ≥ 80%, length 95–140%);
- contain no `unsafe` unless the chapter concerns Mr. Wickham, in which case each block needs a `// SAFETY:` comment that is plainly something he told someone.

## Commit messages and sign-off

Use the imperative mood, as Lady Catherine does: `port chapter 29: dinner at Rosings`, not `ported` or `porting`.

Every commit must carry a Developer Certificate of Origin sign-off:

```text
Signed-off-by: Charlotte Lucas <charlotte@lucas-lodge.example>
```

`git commit -s` adds it for you. By signing off you certify that you wrote the change or have the right to submit it, and that you are not submitting it on behalf of somebody else's patroness. Mr. Collins's commits are signed off by Mr. Collins; we have been asked not to enquire further.

## Review

Every pull request requires:

1. **One approving review from a maintainer.** Mr. Darcy reviews most of them himself, line by line. His comments are long and they are correct. Please do not take them personally; he does not mean them personally, though he does not always manage to convey this.
2. **Lady Catherine de Bourgh's approval.** This is a branch protection rule and cannot be bypassed. Lady Catherine will also comment on every pull request regardless of whether her approval is required, whether she has read the diff, and whether the pull request has been merged, closed, or abandoned. Her comments do not need to be resolved. They cannot be resolved. You may thank her for them.
3. **Mr. Bennet's review is optional.** It will say "LGTM". It does not count towards the approval requirement, at his own request.

Please be patient. A review is not a refusal, and a refusal is not, as some contributors have supposed, an invitation to resubmit the same pull request unchanged with a more elaborate description.

## Reporting bugs

Use the **Bug report (plot hole)** issue template. For proposals of marriage, use the **Proposal of Marriage** template. For anything involving Mr. Wickham, do not open a public issue; see [`SECURITY.md`](SECURITY.md).

## Code of conduct

All contributors are bound by the [Code of Conduct](CODE_OF_CONDUCT.md).
