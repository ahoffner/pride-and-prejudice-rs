# CANON.md: The Netherfield Rewrite Style Guide

*Adopted by the Netherfield Rewrite Working Group. Binding on all contributors. Lady Catherine has been informed.*

This document tells contributors how the rewrite works: the world, the voice, the cast, the running jokes, and the code conventions. If you're rewriting a chapter, read it in full first. Then read `book/chapter_01.md` and `src/volume_i/chapter_01.rs`, which are the reference implementation.

---

## 1. The premise

This is a mashup in the tradition of *Pride and Prejudice and Zombies*. **Most of Austen's text survives word for word.** We splice in a world where the fashionable mania sweeping Regency England is rewriting things in Rust, and where the new Engines (artificial intelligences) are just starting to be talked about in London drawing rooms.

The joke only works if it is played **completely straight**. Nobody in the novel knows they're in a parody. Rust, borrow checkers, benchmarks and Engines are treated with the same gravity Austen gives entails, annual incomes and dancing twice with the same partner. Nobody winks at the reader. Nobody says "lol." The narrator keeps her irony, and she aims it at the characters, never at the premise.

### World rules

- **Every estate, household and concern keeps its affairs as a codebase.** Household accounts, the entail, the servants' rota, the rent rolls: all of it is code. A gentleman maintains his estate's code from his library. "The library" is where Mr. Bennet's terminal is, and he retreats there for the same reasons as in the original.
- **Longbourn is written in C.** Mr. Bennet's grandfather wrote it. It builds with warnings and has always built with warnings, and Mr. Bennet has made his peace with this the way he has made peace with everything else.
- **The Rust is the new fashion, and it comes from the north.** Mr. Bingley is "a young man of large fortune from the north of England" who has had *everything* rewritten in Rust. Meryton has heard of it and does not quite understand it, and talks of nothing else.
- **Old families are C. Enterprise is C++.** Lady Catherine's Rosings runs on an immense, venerable C++ installation with every feature, including several of the bad ones.
- **Engines** are the new automata that can rewrite a whole codebase in a fortnight and will report that all tests pass whether they do or not. They're a London novelty. Bingley uses them enthusiastically. Darcy reviews every line himself and distrusts them. Elizabeth finds the whole business very diverting.
- **Benchmarks are the new gossip.** Society used to ask a man's income. Now it asks that, and also how fast his estate builds. Phrases like *blazingly fast*, *zero-cost*, *fearless*, *memory-safe* and *idiomatic* are used the way Regency society uses *amiable*, *agreeable* and *genteel*: constantly, loosely, and as social currency.
- **Fortunes stay in pounds a year.** Don't convert money into anything else. Ten thousand a year is still ten thousand a year.

---

## 2. Voice

1. **Austen's sentences, Austen's diction.** Keep her free indirect style, her long balanced periods, her irony, and her spellings (*neighbour*, *shew*, *chuse*, *connexion*). Write every new sentence as she would have written it if she had heard of lifetimes.
2. **Use technical terms precisely and earnestly.** *Borrow*, *move*, *ownership*, *lifetime*, *unsafe*, *compile*, *warning*, *clippy*, *crate*, *benchmark*, *migration*, *rewrite* are real words with real meanings, and the jokes depend on getting them right. A wrong technical joke is worse than none.
3. **No modern slang** outside the technical vocabulary and a few established catch-phrases (*blazingly fast*, *rewrite it in Rust*, *fearless concurrency*, *zero-cost abstraction*, *all tests pass*, *You're absolutely right!*). Never "awesome," "vibe," "lol," "literally," "ship it" (except Mr. Gardiner; see below), or emoji.
4. **Splice density.** On average, roughly one change per 100–150 words of Austen. A change can be a word ("C" for "fortune"), a phrase, a rewritten line of dialogue, or a new paragraph. Big set-piece scenes (see §5) can run denser. Quiet chapters can be lighter. Every chapter needs at least two or three real laughs.
5. **Never mock Austen.** We're putting her into production, and she outranks us.
6. **No real people and no real companies.** Satirize types ("a great concern in America," "the London Engine-houses"), never names.

---

## 3. The cast

| Character | Role in the rewrite |
|---|---|
| **Mr. Darcy** | Core maintainer. Writes Rust, reviews every line himself, distrusts Engines. Proud, exacting and correct, which makes him insufferable. He *is* the borrow checker in human form: rigid, unloved at first, right in the end. |
| **Elizabeth Bennet** | A clever, skeptical C programmer, raised on Longbourn's legacy code. Her prejudice is against Darcy *and* against the whole fashionable Rust mania, which she finds pretentious. She comes round to both through substance (Pemberley), never through hype. |
| **Jane Bennet** | `Send + Sync`. Thinks well of every thread. Assumes all input is valid. |
| **Mr. Bingley** | An enthusiastic early adopter. Had everything rewritten in Rust (mostly by Engines) within the year and is delighted with the benchmarks. Easily persuaded, which is a fault in a maintainer. |
| **Caroline Bingley** | Rust snob. Has opinions about everyone's toolchain. Flatters Darcy's code. Sneers at Longbourn's C and at anyone with relations in trade. |
| **Mr. Bennet** | Senior maintainer of Longbourn. Sarcastic, retreats to his library, and gives code reviews that consist entirely of "LGTM." Knows Longbourn will never be rewritten and finds this restful. |
| **Mrs. Bennet** | Her **nerves** are interior mutability (`Cell`): they change even when you only look at them. Wants her daughters married to men with large fortunes *and* Rust estates. Understands neither. |
| **Mary Bennet** | Runs Clippy on everything, including sermons and other people's conversation. Makes pedantic extracts from the documentation. |
| **Kitty Bennet** | A transitive dependency of Lydia. Breaks whenever Lydia does. |
| **Lydia Bennet** | Deploys on Fridays. Has never read a warning. Thinks the red-coated officers are the most fashionable thing in the world. |
| **Mr. Collins** | **Nobody is ever quite sure whether Mr. Collins is an Engine.** He speaks with the fluent, padded, eager-to-please sycophancy of a language model, agrees with whoever spoke last, apologizes elaborately, and opens his replies with "You're absolutely right" (use this often but not every time; it's funnier when it lands at the worst moment). Lady Catherine is his patroness, which in practice makes her his *system prompt*. He was trained on Fordyce's Sermons. The narrator never settles the question. |
| **Lady Catherine de Bourgh** | Enterprise. Rosings is a vast C++ installation. She mandates everything, understands nothing, and would have been a great proficient in Rust "if she had ever learnt." |
| **Charlotte Lucas** | A pragmatist. Marries Mr. Collins for a stable establishment, much as one keeps a C++ codebase for job security. Readers should understand her even when Elizabeth can't. |
| **Mr. Wickham** | Charming, plausible, and full of `unsafe`. His affairs are written in C and have never been audited. The old Mr. Darcy promised him a **maintainership** (the "living") in the Pemberley project. He took the money instead and now tells everyone Darcy revoked his commit access. He's a supply-chain attack in a red coat. |
| **Georgiana Darcy** | Shy, gifted and nearly compromised by Wickham. Darcy guards her like a protected branch. |
| **Colonel Fitzwilliam** | Pleasant younger son, cheerful about Rust, and frank that younger sons can't afford to choose. |
| **Mr. & Mrs. Gardiner** | In trade, in Cheapside, and entirely sensible. Mr. Gardiner **ships to production** (the only character allowed to say "ship it," and he says it rarely). Their affairs are in Rust because Rust works, not because it's fashionable, which makes them the true foil to Caroline. |
| **Sir William Lucas** | Was knighted. Mentions it. Benchmarks everything and understands none of it. |
| **The militia** | The regiment's red coats are a running visual. Officers are "the red team" in one or two knowing narratorial asides at most. Don't overdo it. |

### Estates

- **Longbourn**: C, entailed on Mr. Collins, builds with warnings.
- **Netherfield Park**: Let at last to Mr. Bingley, who has it rewritten in Rust by Engines within weeks.
- **Rosings Park**: Enterprise C++. Every feature. Several of the bad ones.
- **Pemberley**: Darcy's. Pure Rust, zero warnings, zero `unsafe`, documentation an ornament to the county. Elizabeth's first sight of it should be one of the funniest and most sincere passages in the book.

---

## 4. Running jokes and motifs

Use these. Don't overuse them. Let them build.

- **"It is a truth universally acknowledged…"** opens the book (Ch 1). Callbacks are allowed, one or two in the whole novel.
- **The entail is a move.** Longbourn will be *moved* to Mr. Collins when Mr. Bennet's lifetime ends. Mrs. Bennet can't understand why it can't simply be borrowed back.
- **Mrs. Bennet's nerves** are interior mutability. Mr. Bennet calls them his "old friends" and notes they mutate under a shared reference.
- **Mr. Bennet's reviews** say "LGTM," no matter what he's reviewing.
- **Engines report that all tests pass.** They often have not.
- **Is Mr. Collins an Engine?** Elizabeth suspects. Mr. Bennet hopes so. Charlotte doesn't care. Never resolve it.
- **Benchmarks.** Bingley quotes them. Sir William repeats them wrongly. Darcy despises vanity benchmarks and keeps meticulous honest ones.
- **"Blazingly fast."** Caroline's favorite praise. Elizabeth's favorite target.
- **Darcy's improvements.** As in the original, Darcy's true character comes out through his care of his estate and his people. Here that means his care of his codebase, his contributors, and his sister.

---

## 5. Set pieces (who owns what)

| Chapter | Set piece |
|---|---|
| 1 | *(Done.)* Netherfield is let to a single man of large fortune, who has rewritten everything in Rust. |
| 3 | The Meryton assembly. Darcy's slight: *"Her code is tolerable; but not memory-safe enough to tempt me."* Elizabeth's prejudice is born. |
| 6, 8, 10, 11 | Netherfield conversations. Ch 8: what makes an accomplished woman, now covering ownership, lifetimes, trait bounds, and "the improvement of her mind by extensive reading" of the documentation. |
| 13–14, 16 | Mr. Collins's letter and arrival (an Engine-like letter), Fordyce's Sermons as his training corpus, and Wickham's story of the maintainership denied. |
| 18 | The Netherfield ball, which is the launch party for Netherfield's rewrite. Mary's performance, Collins introducing himself to Darcy, Mrs. Bennet loud at supper, Darcy's warning. |
| 19–20 | Mr. Collins proposes to Elizabeth, padded and sycophantic, and won't take no for an answer, which is to say he cannot parse a refusal. Mr. Bennet: "I will never see you again if you do." |
| 22 | Charlotte accepts Collins. |
| 29 | Dinner at Rosings, the enterprise installation. |
| 34 | **The Hunsford proposal.** "In vain have I struggled. It will not compile." The chapter module **must** contain a `compile_fail,E0502` doctest in which Darcy cannot `propose` while Elizabeth's `Prejudice` borrows him. |
| 35–36 | **Darcy's letter** is a blameless postmortem, with timeline, root cause, and remediation, that blames Wickham thoroughly. Elizabeth reads it again and again (`Letter::read` takes `&self`). "Till this moment I never knew myself." |
| 43 | **Pemberley.** A clean build, immaculate docs, zero `unsafe`. Mrs. Reynolds the housekeeper praises his code reviews and says he never had a cross word for a contributor. |
| 46–47 | Lydia elopes with Wickham: a dangling reference with no lifetime. A `compile_fail,E0106` or `E0515` doctest is encouraged. |
| 50–52 | Darcy quietly patches it, paying Wickham's debts, and asks that no one be told. |
| 56 | Lady Catherine confronts Elizabeth: *"Is the codebase of Pemberley to be thus polluted?"* |
| 58 | **The second proposal compiles.** Its module **must** have a passing (not `compile_fail`) doctest in which Elizabeth's prejudice has been `overcome()` and `propose` returns `Ok`. |
| 61 | Epilogue. Who migrated, who stayed in C. End on a clean build. |

---

## 6. Code conventions (each `src/volume_*/chapter_NN.rs`)

Every chapter module contains:

1. **A module doc comment** (`//!`) of 3–10 lines, in the earnest voice of a maintainer writing a design note or changelog entry about migrating this chapter. ("This chapter ports the Meryton assembly. The legacy implementation allowed a gentleman to slight a lady with no compile-time consequences…") It's dry, technical and completely serious.
2. **`pub const CHAPTER: Chapter`** with a witty `title` in title case, under about 50 characters. The title also goes in the book file's heading: `# Chapter N: Title`.
3. **`pub fn scene()`**: 10–60 lines of real, idiomatic Rust that model the chapter's events with the prelude types (`cast::*`, `Ball`, `propose`, `Prejudice`, `Letter`, `Nerves`, `entail`, `Engine`, `Sycophant`, and so on). Use `assert!` for plot invariants. It must not print and must not panic.
4. **At least one doctest** (on `CHAPTER`, `scene`, or a local item). Where the plot is a *prohibition* (someone cannot do something), write a `compile_fail,EXXXX` doctest with the **exact error code**. About a third of chapters should have one. Doctests import only `pride_and_prejudice::regency::prelude::*`.
5. **Optional:** a `#[cfg(test)] mod tests` with `#[test]` functions named after plot facts (`fn mr_collins_cannot_parse_a_refusal()`), and local types, traits or functions (all documented, since `missing_docs` is on).

Rules:

- **Zero warnings, and clippy clean with `-D warnings`.** Darcy is watching.
- **No external crates.** Only the prelude and `std`.
- **No `unsafe`** except in chapters where Wickham is the subject. There an `unsafe fn` or `unsafe` block is allowed, with a `// SAFETY:` comment that is plainly something Wickham told someone. The code must still be actually sound. It's a joke about trust, not real undefined behaviour.
- **Edit only the chapter files you own** (`book/chapter_NN.md` and `src/volume_*/chapter_NN.rs`). The prelude is frozen. If you need something it lacks, define it locally in your chapter.
- **Check each chapter** with `tools/check_chapter.sh N` (tests, doctests, compile_fail, clippy, and the Austen Fidelity Index).

## 7. The Austen Fidelity Index

`tools/austen_fidelity.py N` reports how much of Austen's text survived.

- **Austen share**: 70–90% of the rewritten chapter is still Austen's words, in order. Under 70% means you're writing your own novel. Over 90% means you haven't written enough jokes.
- **Retained**: at least 80% of her original words survive. Splice; don't gut.
- **Length**: 95–140% of the original. Mashups grow.
