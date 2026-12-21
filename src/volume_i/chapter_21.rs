//! # Chapter 21: Abandoned, With All Tests Passing
//!
//! Ports Miss Bingley's letter and the removal of the Netherfield party to
//! town.
//!
//! The legacy implementation left Mr. Bingley's whereabouts to be inferred
//! from correspondence, which allowed Miss Bennet to go on believing he was
//! available in Hertfordshire long after he had been moved to London. We now
//! model the removal as a move: once Mr. Bingley is in town, any attempt to
//! seat him at a Longbourn dinner is rejected at compile time (see
//! [`follow_him_thither`]).
//!
//! The Netherfield rewrite is left in the hands of the Engines, which report
//! that all tests pass. The test suite has been reviewed and found to be empty.

use crate::regency::prelude::*;

/// Chapter 21.
pub const CHAPTER: Chapter = Chapter {
    number: 21,
    volume: Volume::I,
    title: "Abandoned, With All Tests Passing",
    text: include_str!("../../book/chapter_21.md"),
    scene,
};

/// Miss Bingley's letter, as received at Longbourn on hot-pressed paper.
pub const CAROLINES_LETTER: Letter = Letter::new(
    "Caroline Bingley",
    "Jane Bennet",
    "The Engines are to remain at Netherfield and finish the migration. \
     They report that all tests pass. I really do not think Georgiana Darcy \
     has her equal.",
);

/// The number of tests in the Netherfield test suite, as counted by Mr. Darcy.
pub const NETHERFIELD_TESTS: usize = 0;

/// Whether "all tests pass", in the sense the Engines intend.
///
/// Vacuously true of an empty suite, which is the only sense in which
/// Miss Bingley's letter is entirely honest.
///
/// ```
/// let suite: [bool; 0] = [];
/// assert!(suite.iter().all(|passed| *passed)); // all tests pass
/// ```
pub fn all_tests_pass(results: &[bool]) -> bool {
    results.iter().all(|passed| *passed)
}

/// The party resolves to follow Mr. Bingley to town, taking him with them.
///
/// Takes ownership. Once he is in Grosvenor Street, he cannot be invited
/// to a family dinner at Longbourn, however many courses are promised:
///
/// ```compile_fail,E0382
/// use pride_and_prejudice::regency::prelude::*;
/// let bingley = cast::mr_bingley();
/// let town: Vec<Person> = vec![bingley]; // they follow him thither
/// let mut dinner = Ball::at("Longbourn (two full courses)");
/// dinner.attend(&bingley); // error[E0382]: borrow of moved value: `bingley`
/// # drop(town);
/// ```
pub fn follow_him_thither(bingley: Person) -> Vec<Person> {
    vec![bingley, cast::caroline_bingley(), cast::mr_darcy()]
}

/// The scene: the letter from Netherfield.
pub fn scene() {
    let bingley = cast::mr_bingley();
    let jane = cast::jane_bennet();
    let netherfield = cast::netherfield();
    let engine = Engine { model: "Netherfield No. 4" };
    let nerves = Nerves::new();

    // The Engines are left to finish the migration.
    let (_source, report) = engine.rewrite("netherfield.c");
    assert!(report.contains("All tests pass"));
    assert!(all_tests_pass(&[true; NETHERFIELD_TESTS]), "vacuously");
    assert!(!netherfield.compiles_without_warnings, "nobody has run the build");

    // The whole party have left, and without any intention of coming back.
    let grosvenor_street = follow_him_thither(bingley);
    assert_eq!(grosvenor_street.len(), 3);
    assert!(grosvenor_street.iter().any(|p| p.name == "Mr. Bingley"));

    // Jane reads it. Elizabeth listens with all the insensibility of distrust.
    assert!(CAROLINES_LETTER.read().contains("Georgiana"));
    assert_eq!(CAROLINES_LETTER.to, jane.name);
    assert!(!jane.heart().is_engaged(), "a thousand things may arise in six months");

    // Mrs. Bennet hears only of the departure of the family.
    nerves.mention();
    assert!(nerves.flutters() > 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_tests_pass_when_there_are_no_tests() {
        assert!(all_tests_pass(&[]));
    }

    #[test]
    fn one_honest_test_would_have_sufficed() {
        // Mr. Darcy's suggestion, declined in favour of leaving for town.
        assert!(!all_tests_pass(&[false]));
    }

    #[test]
    fn caroline_is_incapable_of_wilfully_deceiving_anyone() {
        // Jane's reading. The letter is read through a shared borrow, as
        // often as she likes, and says the same thing every time.
        let first = CAROLINES_LETTER.read();
        let second = CAROLINES_LETTER.read();
        assert_eq!(first, second);
    }
}
