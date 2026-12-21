# Migrating from the 1813 edition

This guide is for readers, scholars, and dependent works upgrading from *Pride and Prejudice* 1.0.0 (Austen, 1813; "the legacy implementation") to 1.8.13 (this crate).

Most readers will need to change nothing. The prose is preserved: by policy, at least 80 per cent of Austen's words in every chapter survive in their original order (see the Austen Fidelity Index, [`docs/CANON.md`](docs/CANON.md) §7). Plot, characters, and outcomes are fully backwards-compatible. Everyone who married in 1813 still marries in 1.8.13, to the same person, in the same chapter.

What has changed is what the novel *permits*. A number of behaviours that the legacy implementation allowed silently are now compile-time errors. Where your reading depended on those behaviours, you will need to update it. Each breaking change is listed below with a before-and-after example and the error you can expect.

The legacy implementation remains available in [`legacy/`](legacy/) for comparison and for those who cannot yet upgrade. It is unmaintained except by Mr. Bennet, which is to say it is unmaintained.

---

## Summary of breaking changes

| # | Change | Error if you don't migrate | Affected chapters |
|---|---|---|---|
| 1 | Proposals require `&mut` to both parties | `E0502` | 1, 18, 34 (58 compiles) |
| 2 | The entail is a move | `E0382` / `E0505` | 13, 23, 47 |
| 3 | Mrs. Bennet's nerves are `Cell` | none (that is the point) | everywhere |
| 4 | Mr. Wickham is now `unsafe` | `E0133` | 16, 26, 35, 52 |
| 5 | `Person` is no longer `Clone` | `E0599` | 43 (and all gossip) |
| 6 | Refusals are values, not suggestions | `unused_must_use`, unhandled `Result` | 19, 20, 34 |
| 7 | Letters are read through `&self` | none | 35, 36 |
| 8 | Engagements are `#[must_use]` | `unused_must_use` | 55, 58 |

---

## 1. Proposals require `&mut`

In the legacy implementation, a gentleman could propose to a lady at any time, including while she held an active and well-founded prejudice against him, and while he held a considerable pride of his own. The proposal went through. It was refused, at length, in a parsonage in Kent, but nothing prevented it from being *made*.

In 1.8.13, `propose` takes exclusive (`&mut`) references to both parties. If any shared borrow of either party is still alive (a `Prejudice` formed at an assembly, a `Pride` of situation), the proposal does not compile.

**Before (1813):**

```c
/* Hunsford parsonage. No checks. */
struct person *darcy = &g_people[DARCY];
struct person *elizabeth = &g_people[ELIZABETH];
struct prejudice *p = form_prejudice(elizabeth, darcy, "the assembly at Meryton");
propose(darcy, elizabeth);   /* compiles; she says no; he is astonished */
```

**After (1.8.13):**

```rust
use pride_and_prejudice::regency::prelude::*;

let mut darcy = cast::mr_darcy();
let mut elizabeth = cast::elizabeth_bennet();

let prejudice = Prejudice::form(&darcy, "the assembly at Meryton");
// ... a letter, a visit to Derbyshire, a great deal of reflection ...
prejudice.overcome(); // the borrow ends here

let engagement = propose(&mut darcy, &mut elizabeth, Answer::Yes)?;
let _marriage = marry(engagement);
# Ok::<(), Refusal>(())
```

If you try to propose while the prejudice is still held, you will see:

```text
error[E0502]: cannot borrow `darcy` as mutable because it is also borrowed as immutable
```

**Migration note.** Readers sometimes ask how, given this change, the first proposal in Chapter 34 is preserved. It is preserved as a `compile_fail` doctest. The proposal is attempted; the compiler refuses it; this is recorded in the test suite as the expected outcome. We consider this more faithful to the original, not less: in the 1813 edition the proposal also failed, it merely took longer to say so.

## 2. The entail is a move

In the legacy implementation, Longbourn is entailed on Mr. Collins, but the code did not express this anywhere. Mr. Bennet could go on using the estate, and Mrs. Bennet could go on planning around it, right up until the moment it was gone.

In 1.8.13, `entail` takes the `Estate` by value. After the call, the previous binding is moved-from and cannot be used.

**Before (1813):**

```c
/* DO NOT TOUCH: entailed 1771 */
struct estate *longbourn = &g_estates[LONGBOURN];
entail(longbourn, collins);     /* longbourn still points at the estate */
printf("%s\n", longbourn->name); /* works, for now. nobody knows for how long */
```

**After (1.8.13):**

```rust
use pride_and_prejudice::regency::prelude::*;

let longbourn = cast::longbourn();
let collins = cast::mr_collins();
let inheritance = entail(longbourn, &collins);
assert_eq!(inheritance.estate.name, "Longbourn");
assert_eq!(inheritance.heir, "Mr. Collins");
// longbourn.name  // error[E0382]: borrow of moved value: `longbourn`
```

**Migration note for Mrs. Bennet.** You cannot borrow it back. A move is not a borrow. A borrow is temporary and is returned; a move is permanent and is not. We understand that this is the hardest thing in the world. We have checked, and it is also correct.

## 3. Mrs. Bennet's nerves are `Cell`

The legacy implementation treated Mrs. Bennet's nerves as ordinary mutable state. In practice they were mutated by anybody who mentioned them, which in a strict reading of the 1813 edition should have required exclusive access, and which in fact happened constantly, under shared reference, from every room in the house.

In 1.8.13 they are modelled honestly, with interior mutability.

**Before (1813):**

```c
int g_nerves; /* global. everyone writes to it. nobody locks it. */

void mention_nerves(void) { g_nerves++; } /* called from 214 sites */
```

**After (1.8.13):**

```rust
use pride_and_prejudice::regency::prelude::*;

let nerves = Nerves::new();
let mr_bennet = &nerves;   // a shared reference
let elizabeth = &nerves;   // another shared reference
mr_bennet.mention();
elizabeth.mention();
assert_eq!(nerves.flutters(), 2); // changed, through `&`, as they always did
```

**Migration note.** `Nerves` is `!Sync`. They may not be shared across threads. We are aware that in the legacy implementation they were shared across the whole of Hertfordshire.

## 4. Mr. Wickham is now `unsafe`

The legacy implementation trusted Mr. Wickham. Every house received him; every tradesman extended him credit; every young lady believed his account of the maintainership he had been denied. None of this was checked. See [`SECURITY.md`](SECURITY.md), CVE-1811-WICKHAM.

In 1.8.13, any code that relies on Mr. Wickham's account of himself must be inside an `unsafe` block, with a `// SAFETY:` comment stating the invariant the caller is trusting.

**Before (1813):**

```c
/* he seems so very agreeable */
char *story = wickham_tell_story();
believe(elizabeth, story);
```

**After (1.8.13):**

```rust
/// Mr. Wickham's account of the Pemberley living.
///
/// # Safety
///
/// The caller must have independently verified the account. Nobody has.
unsafe fn wickhams_account() -> &'static str {
    "The late Mr. Darcy bequeathed me the next presentation of the best living in his gift."
}

// SAFETY: He told me so himself, and he has such an open, pleasing manner.
let story = unsafe { wickhams_account() };
assert!(!story.is_empty());
```

Calling it without the block is an error:

```text
error[E0133]: call to unsafe function `wickhams_account` is unsafe and requires unsafe block
```

**Migration note.** This change does not make Mr. Wickham safe. Nothing does. It makes every place that trusts him greppable, which in a codebase as in a regiment is most of the battle. `git grep 'SAFETY:'` will now produce a complete list of everyone he has lied to, together with what he told them.

**Migration note (2).** Mr. Darcy's remediation in Chapters 50–52 contains no `unsafe` at all. He paid Mr. Wickham's debts in entirely safe code, shipped it without a changelog entry, and asked that nobody be told. The only `unsafe` in Chapter 52 is Mr. Wickham's own account of the affair, and its `// SAFETY:` comment is as true as the rest of his conversation.

## 5. `Person` is no longer `Clone`

The legacy implementation allowed persons to be freely duplicated. In practice this meant that a gentleman could be at one assembly and also, by report, in several drawing-rooms at once, each holding a different opinion of him. In 1.8.13 there is only one of each person. Opinions must borrow.

```rust,compile_fail,E0599
use pride_and_prejudice::regency::prelude::*;
let darcy = cast::mr_darcy();
let what_meryton_thinks = darcy.clone(); // error[E0599]
```

**Migration note.** If your code relied on cloning Mr. Darcy to reason about him in his absence, take a `&Person` instead. If your code relied on cloning Mr. Collins, we were not able to establish whether that was possible in the first place (see RFC 0001, Unresolved Questions).

## 6. Refusals are values, not suggestions

In the legacy implementation, a refusal was a string. Some callers parsed it. Mr. Collins did not.

In 1.8.13, `propose` returns `Result<Engagement, Refusal>`. A refusal is an `Err` and must be handled.

**Before (1813):**

```c
if (propose(collins, elizabeth) != 0) {
    /* "it is usual with young ladies to reject the addresses of the man
     *  whom they secretly mean to accept" -- retry */
    propose(collins, elizabeth);
}
```

**After (1.8.13):**

```rust
use pride_and_prejudice::regency::prelude::*;

let mut collins = cast::mr_collins();
let mut elizabeth = cast::elizabeth_bennet();
match propose(&mut collins, &mut elizabeth, Answer::No("You could not make me happy")) {
    Ok(_) => unreachable!("not in any edition"),
    Err(refusal) => assert_eq!(refusal.reason, "You could not make me happy"),
}
```

**Migration note.** `Answer::No` does not mean `Answer::Yes` later. Retrying a refused proposal in a loop is a bug.

## 7. Letters are read through `&self`

`Letter::read` takes `&self` and may be called any number of times. This is not a breaking change; we list it because readers migrating Chapter 36 have asked whether there is a limit. There is not. Elizabeth's reading count is unbounded in 1.8.13 as it was in 1813.

`Letter::burn` takes `self` and consumes the letter. It is provided for completeness. It is not called.

## 8. Engagements are `#[must_use]`

An `Engagement` that is created and never passed to `marry` produces a warning. In the 1813 edition this was the situation in Chapters 46–49, and it was handled, at great private expense, by a third party. The warning makes the situation visible earlier, to everyone, which we are assured is how Lydia would have wanted it.

---

## Deprecated without replacement

- **Dancing more than twice with the same partner.** Still possible (`Ball::dance` takes `&mut`, not a count), but `Ball::times_danced` is now public and Mrs. Bennet has read access.
- **"First Impressions".** The 0.1.0 API was removed before 1.0.0 and is not coming back. See [`CHANGELOG.md`](CHANGELOG.md).

## Getting help

If you are stuck on a migration, open an issue. If your migration involves a proposal, use the **Proposal of Marriage** issue template. If it involves Mr. Wickham, do not open an issue: see [`SECURITY.md`](SECURITY.md).
