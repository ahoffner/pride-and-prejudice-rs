---
name: Proposal of Marriage
about: Request that two `Person`s be joined by `propose` and `marry`
title: "[proposal] <suitor> -> <beloved>"
labels: proposal, needs-consent
assignees: ''
---

<!--
Thank you for proposing. Please note:

* `propose` requires exclusive (`&mut`) access to both parties. If any
  outstanding `Prejudice` or `Pride` holds a shared borrow of either party,
  your proposal will not compile. This is not a bug. It is Chapter 34.
* Proposals are not accepted on behalf of third parties. Mrs. Bennet, this
  means you.
* The maintainers do not merge proposals; the beloved does.
-->

## Parties

- **Suitor:** <!-- e.g. Mr. Collins -->
- **Beloved:** <!-- e.g. Elizabeth Bennet -->
- **Suitor's fortune (per annum):** £
- **Suitor's stack:** <!-- C / C++ / Rust -->

## Motivation

<!--
In the suitor's own words. Please keep this under 1,500 words. The template
was introduced after a submission which opened with the suitor's reasons for
marrying, numbered, and proceeded to the beloved only at item three.
-->

## Outstanding borrows

Confirm that none of the following is currently held against either party:

- [ ] `Prejudice` (e.g. formed at an assembly, or on the representation of an officer of the militia)
- [ ] `Pride` (e.g. of birth, of situation, or of zero-warning builds)
- [ ] A prior `Engagement` that has not been consumed by `marry`
- [ ] An entail

## Expected answer

- [ ] `Answer::Yes`
- [ ] `Answer::No(reason)`. I understand that a refusal is a valid response and that I must handle the `Err` without panicking.
- [ ] I have been told that young ladies refuse the first time in order to increase suspense. **I understand that this is not how `Answer::No` works.**

## Approvals

- [ ] The beloved
- [ ] The beloved's father (`LGTM` is sufficient)
- [ ] Lady Catherine de Bourgh (she will comment regardless; her approval is not required unless the suitor is her nephew, in which case it will not be given)
