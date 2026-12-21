//! # Chapter 24: She Thinks Well of Every Thread
//!
//! Ports Miss Bingley's second letter and the sisters' conversation that
//! follows it.
//!
//! The legacy implementation described Miss Bennet's temper as "angelic",
//! which is not a checkable property. We have replaced it with the auto
//! traits `Send` and `Sync`, which are. Jane may be moved to any thread and
//! shared with every thread at once, and the compiler verifies this without
//! being asked, as Jane would wish.
//!
//! Mrs. Bennet's [`Nerves`] are not `Sync`, owing to their interior
//! mutability. This is a property of the type, not a criticism of the lady,
//! and reviewers are asked not to raise it with her.

use crate::regency::prelude::*;

/// Chapter 24.
pub const CHAPTER: Chapter = Chapter {
    number: 24,
    volume: Volume::II,
    title: "She Thinks Well of Every Thread",
    text: include_str!("../../book/chapter_24.md"),
    scene,
};

/// Universal good-will: may be extended to anything that can safely be
/// shared, which in Jane's opinion is everything.
pub fn think_well_of<T: Send + Sync>(_anyone: &T) -> bool {
    true
}

/// Share a person's good opinion with every thread at once, without a lock.
///
/// Jane's candour is `Send + Sync`, and is offered to the whole neighbourhood
/// concurrently. Every thread returns the same verdict:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// use std::thread;
/// let jane = cast::jane_bennet();
/// let verdicts: Vec<bool> = thread::scope(|s| {
///     let handles: Vec<_> = (0..4).map(|_| s.spawn(|| jane.name == "Jane Bennet")).collect();
///     handles.into_iter().map(|h| h.join().unwrap()).collect()
/// });
/// assert!(verdicts.iter().all(|&v| v)); // fearless concurrency
/// ```
///
/// Her mother's nerves cannot be shared in the same way. They mutate under a
/// shared reference, and `Cell` is not `Sync`:
///
/// ```compile_fail,E0277
/// use pride_and_prejudice::regency::prelude::*;
/// use std::thread;
/// let nerves = Nerves::new();
/// thread::scope(|s| {
///     s.spawn(|| nerves.mention()); // error[E0277]: `Cell<u32>` cannot be shared between threads safely
///     s.spawn(|| nerves.mention());
/// });
/// ```
pub fn universal_good_will(people: &[Person]) -> usize {
    std::thread::scope(|s| {
        let handles: Vec<_> = people.iter().map(|p| s.spawn(move || think_well_of(p))).collect();
        handles.into_iter().filter_map(|h| h.join().ok()).filter(|&kind| kind).count()
    })
}

/// The scene: hope is over, entirely over.
pub fn scene() {
    let letter = Letter::new(
        "Caroline Bingley",
        "Jane Bennet",
        "We are all settled in London for the winter. Mr. Darcy has undertaken to review \
         the Netherfield migration himself.",
    );
    assert!(letter.read().contains("winter"));

    // Jane thinks well of everybody, concurrently, and without a lock.
    let neighbourhood = [
        cast::mr_bingley(),
        cast::caroline_bingley(),
        cast::charlotte_lucas(),
        cast::mr_collins(),
        cast::mr_darcy(),
        cast::mr_wickham(),
    ];
    assert_eq!(universal_good_will(&neighbourhood), neighbourhood.len());

    // Elizabeth's good opinion is not so widely shared.
    let lizzy = cast::elizabeth_bennet();
    let thought_well_of = neighbourhood.iter().filter(|p| p.name == "Mr. Wickham").count();
    assert_eq!(thought_well_of, 1, "still fewer of whom I think well");
    assert!(think_well_of(&lizzy));

    // Mrs. Bennet repines on a single thread.
    let nerves = Nerves::new();
    for _day in 0..7 {
        nerves.mention();
    }
    assert!(nerves.flutters() >= 7, "she had the same story to repeat every day");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_send_sync<T: Send + Sync>() {}

    #[test]
    fn jane_is_send_and_sync() {
        assert_send_sync::<Person>();
    }

    #[test]
    fn jane_thinks_well_even_of_mr_darcy() {
        assert!(think_well_of(&cast::mr_darcy()));
    }

    #[test]
    fn mr_wickham_has_never_been_audited() {
        // He passes the auto-trait check. That is the whole of the audit.
        assert_send_sync::<Person>();
        assert_eq!(cast::mr_wickham().stack, Language::C);
    }
}
