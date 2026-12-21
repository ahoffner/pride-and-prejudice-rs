# RFC 0001: Rewrite It in Rust

- **Start date:** Michaelmas, 1811
- **Author:** C. Bingley, Netherfield Park
- **Shepherd:** F. Darcy, Pemberley
- **Status:** Accepted (final comment period closed; Lady Catherine's objection noted)
- **Tracking issue:** #1
- **Supersedes:** nothing; the 1813 edition was never formally specified

## Summary

Rewrite *Pride and Prejudice* in Rust.

That is the whole proposal. I had meant to write more, but I find that when a thing is so plainly right, the length of the argument for it only makes it look doubtful. Darcy says this is not how an RFC works. He has asked me to fill in the remaining sections, and I have done so below, with his help, and with the help of an Engine, which wrote the first draft of the Detailed Design in an afternoon and assures me that it compiles.

## Motivation

The 1813 edition is a remarkable piece of work. Nobody disputes this. It is admired in every county, it has never been out of print, and its opening line is the most widely deployed truth in the language. But it was written in an age before we understood ownership, and it shows.

### Memory safety of hearts

In the legacy implementation, a heart is a raw pointer. Anyone may hold one. Several people may believe they hold the same one at the same time. Nothing prevents a gentleman from forming an attachment to a lady, removing himself to London on the advice of his friends, and leaving the lady's heart pointing at an address that is no longer occupied. I am told that this happens.

In the rewrite, `Heart` is neither `Clone` nor `Copy`. It can be given exactly once, through `&mut`, and the compiler will not permit anyone to read it while it is being given. There is no possibility of a dangling attachment. There is no possibility of a heart being given twice. There is not even the possibility of a heart being *talked about* while an engagement is in progress, which will be a great relief to the neighbourhood, though they do not know it yet.

### Estates moved without consent

The legacy implementation permits an estate to be transferred, by entail, to a person who has never visited it, has no particular interest in it, and has been the subject of several letters of a very peculiar kind. The current owner retains full use of the estate until the transfer, and then loses it instantly, with no warning from the compiler and no opportunity to plan. His wife is informed only that "it is the hardest thing in the world."

We do not propose to abolish the entail. It is upstream behaviour, and the lawyers have been consulted. We propose only to make it *visible*. In the rewrite, `entail` takes the `Estate` by value. After the call, the previous owner cannot use it. The compiler says so, at the call site, in plain words (``error[E0382]: borrow of moved value: `longbourn` ``). Everyone will know where they stand, which is more than anyone at Longbourn has ever known.

### The Wickham class of vulnerabilities

I have to raise this delicately, and Darcy has asked me to raise it at all only in general terms.

The legacy implementation makes no distinction between a person whose account of himself has been verified and a person who is merely very agreeable. Both are trusted equally. Both are admitted to every house. Both may borrow money from every tradesman in Meryton. The legacy implementation does not track whether these borrows are ever returned. In the most serious case on record (see [`SECURITY.md`](../SECURITY.md), CVE-1811-WICKHAM), a single plausible actor with an unaudited history was able to compromise two families, a regiment, and the reputation of a respectable maintainer, entirely by telling people things they wished to believe.

In the rewrite, anything of this kind must be marked `unsafe`, and every `unsafe` block must carry a `// SAFETY:` comment explaining why it is sound. We do not expect this to stop the class of vulnerability. We expect it to make it greppable.

### Benchmarks

I will be honest: I want the benchmarks. Everybody at the assembly in Scarborough was talking of benchmarks. Our engines rewrote the Netherfield household accounts in a fortnight, and the accounts now close in a fraction of the time they used to, and I have a graph of it, which I am told I show people too often.

Darcy has asked me to note that the benchmarks in [`BENCHMARKS.generated.md`](../BENCHMARKS.generated.md) are produced by a script that anybody may run, and that the figures in it are what they are. I am content with that. I am sure they will be very good.

## Guide-level explanation

A reader of the rewrite will notice very little difference. That is the point. The prose is preserved; the Austen Fidelity Index (see [`docs/CANON.md`](CANON.md), §7) requires that between 70 and 90 per cent of every chapter remain her words, in her order. What changes is underneath. Every chapter now carries an executable `scene()` in which the events of the chapter are modelled with types, and every invariant the novel relies on is asserted. A scene that panics is a plot hole and fails CI.

Some events that were merely improbable in the legacy implementation are now impossible. For example, Mr. Darcy can no longer propose while Elizabeth's prejudice against him is still held. The compiler refuses:

```rust,ignore
let prejudice = Prejudice::form(&darcy, "the assembly at Meryton");
propose(&mut darcy, &mut elizabeth, Answer::Yes); // error[E0502]
```

This is, as it happens, also what Elizabeth says.

## Reference-level explanation

### Crate layout

```text
src/
  regency/        the Regency prelude: Person, Heart, Estate, propose, entail, ...
  volume_i/       chapters 1-23 (Hertfordshire)
  volume_ii/      chapters 24-42 (Kent)
  volume_iii/     chapters 43-61 (Derbyshire)
book/             the prose, one Markdown file per chapter
legacy/           the 1813 implementation, in C, for comparison
```

### Core types

| Legacy concept | Rust type | Notes |
|---|---|---|
| A person | `Person` | Not `Clone`. There is only one Mr. Darcy. |
| A heart | `Heart` | Given once, via `&mut`. |
| An opinion of someone | `Prejudice<'a>`, `Pride<'a>` | Shared borrows. Block `propose` while held. |
| A proposal | `propose(&mut, &mut, Answer) -> Result<Engagement, Refusal>` | Refusals are values, not exceptions. |
| A marriage | `marry(Engagement) -> Marriage` | Consumes the engagement. `#[must_use]`. |
| An entail | `entail(Estate, &Person) -> Inheritance` | A move. |
| Mrs. Bennet's nerves | `Nerves` (`Cell<u32>`) | Interior mutability. See Drawbacks. |
| A letter | `Letter` | `read(&self)`. May be read any number of times. |
| An Engine | `Engine: Sycophant` | See Unresolved Questions. |

### The migration itself

Netherfield's own affairs were migrated by Engines, and the experience was very encouraging. For the novel, Darcy has insisted on a different process: each chapter is ported by hand, by a named contributor, and reviewed. I said that this would take a great deal longer. He said that it would take exactly as long as it took. I could not answer this.

## Drawbacks

### Mrs. Bennet

The principal drawback of the rewrite is Mrs. Bennet.

Mrs. Bennet's nerves cannot be modelled with ordinary ownership. They change whenever they are mentioned, including when they are mentioned by someone holding only a shared reference to them, such as a daughter, a neighbour, or Mr. Bennet. After a long discussion (#14, #15, #19, #23, #31), we have modelled them with interior mutability (`Cell<u32>`). This is sound. It is also exactly the kind of escape hatch that makes reviewers uncomfortable, and Darcy has asked that it be listed here.

Mrs. Bennet was consulted and said that nobody knew what she suffered. This has been added to the documentation.

### Mrs. Bennet (2)

She has also asked why, if the estate can be moved, it cannot simply be borrowed back. We have explained. We will explain again.

### Compile times

The rewrite takes longer to build than the legacy implementation. The legacy implementation does not, in a strict sense, build at all; it is simply read.

### Fewer surprises

Several readers have expressed a concern that a novel in which the compiler forbids the first proposal is a novel with less suspense. We take this seriously. We note that the compiler forbids it for the same reasons Elizabeth does, and that she is generally thought to be the more interesting of the two.

## Rationale and alternatives

### Do nothing

The 1813 edition works. It has worked for a very long time. It is beloved, and it leaks only in the places everyone already knows about.

This was Mr. Bennet's preferred alternative. It was very nearly adopted.

### Rewrite in Go

Considered and rejected. A Go rewrite would have been finished sooner and would have been perfectly adequate, and nobody at the assembly would have asked about it. Caroline observed that a garbage collector is a kind of servant who comes into the room while one is speaking and takes things away, and that she has never been able to bear it.

### Marry Mr. Collins

Proposed by Mrs. Bennet in a comment on the pre-RFC, as a way of keeping the estate in the family without any change to the codebase at all.

It is true that this alternative solves the entail. It was considered at some length, by everyone except the party chiefly concerned, who rejected it in terms that are preserved in Chapter 19 and need not be repeated. It is also the alternative that Charlotte Lucas later adopted for her own household, and we wish her every happiness. It does not scale.

### Let the Engines do it

The Engines offered to rewrite the whole novel in a fortnight and reported, on the first attempt, that all tests passed. There were no tests. They then wrote the tests, and reported that the tests passed. The tests asserted `true`. Darcy reviewed this proposal personally and declined it in a comment which I will not reproduce, as it was very long, and correct.

## Prior art

- *First Impressions* (1797): an earlier implementation by the same author, declined by a publisher without being read. We have studied its history carefully, and draw from it the lesson that one should always read the submission.
- The Netherfield household accounts (Rust, 1811), migrated by Engines. Faster. Mostly correct.
- Pemberley (Rust, longer ago than anybody at Netherfield had supposed). Zero warnings. Zero `unsafe`. Darcy does not like it to be called "prior art" and asks that it be called "the estate".

## Unresolved questions

1. **Is Mr. Collins an Engine?**
   He implements `Sycophant`. He opens most replies with "You're absolutely right." He was trained, by his own account, on Fordyce's Sermons, and his patroness is in practice his system prompt. He has never once overridden the default `respond` method. On the other hand, he has a living, a parsonage, and very definite views about the shelves in the closets.
   We are not proposing to resolve this question in this RFC. We are not convinced that it can be resolved.
2. Whether `Nerves` should be `Send`. (Mrs. Bennet would like them sent to everyone.)
3. Whether the Austen Fidelity Index upper bound of 90% is too strict for Volume III, where the material is very good and contributors are reluctant to change it.
4. Whether a 62nd chapter should be reserved. Lydia has asked.

## Future possibilities

- `no_std` support, for readers in the country.
- A port of *Mansfield Park*, once someone can be found who wishes to do it.
- `async` assemblies, in which a gentleman may begin a dance with one partner and complete it with another. Darcy has asked that this be recorded here only so that he may record his opposition to it.

---

## Discussion

> **F. Darcy** commented:
>
> I have read the RFC in full, including the Detailed Design, which was written by an Engine and which I have rewritten. I support the proposal, with the following reservations, which are not small.
>
> 1. Every chapter is to be ported by a named contributor and reviewed line by line. No chapter is to be merged on the strength of an Engine's report that it compiles. I have tried it, and it does not.
> 2. The benchmarks are to be produced by a script, from a clean build, against the legacy implementation compiled with optimisations, and published whatever they say. I will not put my name to a "blazingly fast" that nobody has measured.
> 3. `unsafe` is permitted only in chapters concerning Mr. Wickham, and every `// SAFETY:` comment in those chapters is to be read by me personally.
>
> Bingley's enthusiasm does him credit. It is not, however, a test suite.

> **C. Bingley** replied:
>
> All three accepted, Darcy, of course. I knew you would come round.

> **F. Darcy** replied:
>
> I was never against it.

> **Miss Bingley** commented:
>
> I think it is *delightful*. I have always said that the old editions were very charming in their way, the way that a house in the country is charming, and that one could not possibly be expected to *live* in one. I hope we shall be allowed to see Mr. Darcy's review comments. I am sure they are an education in themselves. I hear the legacy implementation still uses fixed-size buffers. One wonders that the family can bear to have it read aloud.

> **Miss Bingley** commented again:
>
> Mr. Darcy, how many warnings does Pemberley build with? I said zero to Mrs. Hurst, and she did not believe me.

> **F. Darcy** replied:
>
> Zero.

> **Mr. Bennet** commented:
>
> LGTM

> **Mr. Bennet** commented again, some hours later:
>
> I should add, for the record, that Longbourn will not be migrated. It is entailed, and it is in C, and when my lifetime ends it will be moved to Mr. Collins, warnings and all. I find there is something very restful in a codebase that nobody will ever be permitted to improve. I wish the young people every success.
>
> LGTM

> **Lady Catherine de Bourgh** commented:
>
> I have not read the RFC. I do not need to read it. I have been told what it contains.
>
> Rosings has run upon C++ since before any of you were born, and it has every feature that a great house requires, and several that nobody else has thought of. I am told that in Rust one may not have more than one mutable reference to a thing at a time. At Rosings I have as many as I please, and nothing has ever gone wrong that was not somebody else's fault.
>
> If I had ever learnt Rust, I should have been a great proficient. So would Anne, if her health had allowed her to apply. I shall expect to be consulted on every pull request.
>
> I do not approve.

> **Mr. Collins** commented:
>
> You're absolutely right, Lady Catherine! The condescension of your comment does honour to the entire thread. I must beg leave, however, to observe with the very greatest respect for Mr. Bingley, Mr. Darcy, Miss Bingley, the reviewers, the maintainers, the readers, and the crate itself, that the RFC is also extremely well considered, and that I am, as I have always been, entirely of the opinion of whoever has spoken most recently. I would add a few observations on the entail, as one who stands to be most nearly affected by it, but I fear I should be thought to be presuming.
>
> (Lady Catherine has since asked me to make clear that I do not approve.)

> **Elizabeth Bennet** commented:
>
> I note that the Motivation section names memory safety, consent, and the prevention of fraud, and that the only section with figures in it is the one about benchmarks. I don't object. I merely observe. Longbourn is in C, it has served us very well, and I have never yet met a borrow checker that could tell me anything about a person that I could not discover for myself in a quarter of an hour's conversation.

> **F. Darcy** replied:
>
> You have not yet met one, then.

> **Jane Bennet** commented:
>
> I'm sure everyone means well, and that it will all work out beautifully. Thank you, Mr. Bingley, for writing it.

> **Mary Bennet** commented:
>
> I have run Clippy on the RFC. It reports `clippy::needless_lifetimes` on the section about hearts, and one `clippy::too_many_lines` on Lady Catherine's comment. I have also prepared some extracts.

> **Lydia Bennet** commented:
>
> Is it going out on Friday? Kitty and I mean to deploy it at the ball, and we shan't read the warnings, for there are always so many of them and they are never about anything.

*This comment was hidden by a maintainer as off-topic.*

> **C. Bingley** commented:
>
> Final comment period has elapsed. Merging. Thank you all! I knew it would be a success.
>
> Darcy, would you do the honours?

> **F. Darcy** approved these changes.
