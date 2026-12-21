//! # Chapter 13: The Heir Presumptive Writes Ahead
//!
//! Ports the arrival of Mr. Collins's letter, and of Mr. Collins.
//!
//! The legacy implementation treated the entail as a hardship to be
//! complained of at breakfast. We model it as what it always was: a move.
//! [`entail`] takes [`Estate`] by value, and after the call no binding at
//! Longbourn may be used to reach the estate again. Requests to have it
//! "lent back on Sundays" have been closed as working as intended.
//!
//! Whether the letter's author is an [`Engine`] was raised in review and
//! left open. See [`is_engine`].

use crate::regency::prelude::*;

/// Chapter 13.
pub const CHAPTER: Chapter = Chapter {
    number: 13,
    volume: Volume::I,
    title: "The Heir Presumptive Writes Ahead",
    text: include_str!("../../book/chapter_13.md"),
    scene,
};

/// Mr. Collins's letter of the 15th October, as received.
///
/// Opens with a pleasantry, apologises three times, summarises itself, and
/// offers to be regenerated in verse.
pub const OLIVE_BRANCH: Letter = Letter::new(
    "Mr. Collins",
    "Mr. Bennet",
    "I hope this letter finds you in good health. [...] I beg leave to \
     apologise for it; I apologise also for any confusion [...] and for its \
     length. [...] To summarise the principal heads of this letter: first, \
     [...] secondly, [...] thirdly, [...]. Should you wish it, I should be \
     most happy to furnish a shorter version of this letter, or one in a \
     more formal style, or one in verse.",
);

/// How many times a letter apologises. Mary has also counted.
pub fn apologies(letter: &Letter) -> usize {
    letter.read().matches("apologise").count()
}

/// Whether the author of a letter is an Engine.
///
/// Mr. Bennet hopes so. Mrs. Bennet hopes so for different reasons.
/// Elizabeth observes that he offered the letter again in verse, when
/// nobody had asked for it once. The function's signature is as far as
/// the working group was able to agree:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let collins = cast::mr_collins();
/// // A Person. Also a Sycophant. The two are not mutually exclusive.
/// assert_eq!(collins.respond("Things are settled so oddly."), "You're absolutely right!");
/// ```
///
/// Mrs. Bennet's hope, that no machine was ever named in an entail, is
/// correct as far as it goes: [`entail`] asks for a `&Person`, and an
/// [`Engine`] is not one.
///
/// ```compile_fail,E0308
/// use pride_and_prejudice::regency::prelude::*;
/// let brass_plate = Engine { model: "Hunsford-25" };
/// let _ = entail(cast::longbourn(), &brass_plate); // error[E0308]: mismatched types
/// ```
///
/// It does not go very far. `cast::mr_collins()` returns a `Person`, and
/// the entail accepts it. Contributors are reminded that a constructor's
/// return type is a statement about its signature, not its soul.
pub fn is_engine(_letter: &Letter) -> Option<bool> {
    None
}

/// The scene: the letter, the entail, and the arrival at four o'clock.
///
/// Mrs. Bennet would like Longbourn lent back on Sundays. Jane and
/// Elizabeth have often tried to explain:
///
/// ```compile_fail,E0382
/// use pride_and_prejudice::regency::prelude::*;
/// let longbourn = cast::longbourn();
/// let collins = cast::mr_collins();
/// let inheritance = entail(longbourn, &collins);
/// let on_sundays = &longbourn; // error[E0382]: borrow of moved value: `longbourn`
/// # let _ = (inheritance, on_sundays);
/// ```
pub fn scene() {
    let mr_bennet = cast::mr_bennet();
    let collins = cast::mr_collins();
    let nerves = Nerves::new();

    // About a month ago he received this letter. He has read it since.
    for _ in 0..3 {
        assert!(OLIVE_BRANCH.read().starts_with("I hope this letter finds you"));
    }
    assert!(apologies(&OLIVE_BRANCH) >= 2, "beg leave to apologise; and again");
    assert!(OLIVE_BRANCH.read().contains("in verse"), "nobody has asked for it once");

    // The question is raised, and not resolved.
    assert_eq!(is_engine(&OLIVE_BRANCH), None);

    // Nothing can clear Mr. Collins from the guilt of inheriting Longbourn.
    let longbourn = cast::longbourn();
    assert!(!longbourn.compiles_without_warnings);
    let inheritance = entail(longbourn, &collins);
    assert_eq!(inheritance.heir, "Mr. Collins");
    assert_eq!(inheritance.estate.name, "Longbourn");
    nerves.mention();

    // He comes prepared to admire them. He admires everything.
    let remarks = [
        "Things are settled so oddly.",
        "Her daughters have nothing to do in the kitchen.",
        "I am not at all offended.",
    ];
    for remark in remarks {
        assert_eq!(collins.respond(remark), "You're absolutely right!");
    }

    // He continues to apologise for about a quarter of an hour, which is
    // also how long Longbourn takes to build.
    let apology = std::time::Duration::from_secs(15 * 60);
    assert_eq!(apology.as_secs() / 60, 15);

    assert_eq!(mr_bennet.stack, Language::C);
    assert_ne!(collins.stack, Language::Rust, "a patroness at Rosings decides that");
    assert!(nerves.flutters() >= 1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_summary_repeats_what_he_had_told_us_already() {
        // Mary's Clippy objected. Mary was not sure Clippy was right.
        let letter = OLIVE_BRANCH.read();
        assert!(letter.contains("To summarise"));
        assert!(letter.find("To summarise") > letter.find("apologise"));
    }

    #[test]
    fn the_letter_may_be_read_again_without_being_consumed() {
        let first = OLIVE_BRANCH.read();
        let second = OLIVE_BRANCH.read();
        assert_eq!(first, second, "the same, only no shorter");
    }

    #[test]
    fn whether_mr_collins_is_an_engine_remains_open() {
        assert!(is_engine(&OLIVE_BRANCH).is_none());
    }
}
