//! # Chapter 4: Send and Sync
//!
//! Ports the sisters' conversation after the assembly, and the characters of
//! Mr. Bingley and his friend.
//!
//! Miss Bennet's candour is implemented as [`thinks_well_of`], which may be
//! called concurrently from any number of threads and returns `true` on all of
//! them. We did not have to declare that she is `Send + Sync`; the compiler
//! inferred it, as everybody does. Mrs. Bennet's nerves, which hold a `Cell`,
//! are not `Sync`, and cannot be shared across threads. They are shared across
//! the drawing-room instead, which the type system does not model.
//!
//! The Netherfield migration is reproduced here for the record. Its output was
//! merged unread. See the assertion in [`scene`].

use std::thread;

use crate::regency::prelude::*;

/// Chapter 4.
///
/// Jane may be consulted from every thread in the county at once:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// fn share_everywhere<T: Send + Sync>(_: &T) {}
/// let jane = cast::jane_bennet();
/// share_everywhere(&jane); // inferred of her by everybody
/// ```
///
/// Her mother's nerves may not:
///
/// ```compile_fail,E0277
/// use pride_and_prejudice::regency::prelude::*;
/// let nerves = Nerves::new();
/// std::thread::scope(|s| {
///     s.spawn(|| nerves.mention()); // error[E0277]: `Cell<u32>` cannot be shared between threads safely
/// });
/// ```
pub const CHAPTER: Chapter = Chapter {
    number: 4,
    volume: Volume::I,
    title: "Send and Sync",
    text: include_str!("../../book/chapter_04.md"),
    scene,
};

/// Miss Bennet's opinion of a person.
///
/// Takes the good of everybody's character, makes it still better, and says
/// nothing of the bad. Total; pure; thread-safe; and, Elizabeth would add,
/// constant.
pub fn thinks_well_of(_person: &Person) -> bool {
    true
}

/// Whether a lady smiles upon everybody alike. Mr. Darcy considers this a
/// failure to validate input.
pub fn smiles_too_much(lady: &Person) -> bool {
    thinks_well_of(lady) && lady.name == "Jane Bennet"
}

/// The scene: Jane admires Mr. Bingley, and very nearly everybody else.
pub fn scene() {
    let jane = cast::jane_bennet();
    let county = [
        cast::mr_bingley(),
        cast::caroline_bingley(),
        cast::mr_darcy(),
        cast::charlotte_lucas(),
        cast::sir_william_lucas(),
    ];

    // Jane's opinion is consulted on every thread at once. It never contends.
    let opinions: Vec<bool> = thread::scope(|s| {
        let handles: Vec<_> =
            county.iter().map(|person| s.spawn(|| thinks_well_of(person))).collect();
        handles.into_iter().map(|h| h.join().unwrap_or(true)).collect()
    });
    assert!(opinions.iter().all(|&good| good), "you never see a fault in anybody");

    // Mr. Bingley took Netherfield immediately, and the Engines' work likewise.
    let engine = Engine { model: "Netherfield No. 3" };
    let legacy = "/* Netherfield House, its principal rooms */";
    let (rewritten, summary) = engine.rewrite(legacy);
    assert!(summary.contains("All tests pass"));
    // Merged unread. Nobody has yet noticed that nothing was changed.
    assert_eq!(rewritten, legacy);

    // Bingley's estate built very fast; Darcy's built very well.
    let darcy = &county[2];
    assert!(darcy.is_rewritten());
    assert!(cast::pemberley().compiles_without_warnings);
    assert!(!cast::netherfield().compiles_without_warnings);

    // Miss Bennet he acknowledged to be pretty, but she smiled too much.
    assert!(smiles_too_much(&jane));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jane_never_heard_to_speak_ill_of_a_human_being() {
        assert!(thinks_well_of(&cast::caroline_bingley()));
        assert!(thinks_well_of(&cast::mr_wickham()));
    }

    #[test]
    fn compliments_take_elizabeth_by_surprise_never() {
        assert!(!smiles_too_much(&cast::elizabeth_bennet()));
    }
}
