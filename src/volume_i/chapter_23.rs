//! # Chapter 23: An Entail Is Not a Borrow
//!
//! Ports the announcement of Miss Lucas's engagement and Mrs. Bennet's
//! subsequent objections to the entail.
//!
//! In the legacy implementation Mrs. Bennet's position ("why may he not
//! borrow it, and give it back?") was a recurring source of runtime
//! complaints. It is now rejected at compile time: the entail is a move,
//! and a reference held across it is error E0505. This has not reduced the
//! complaints, but it has moved them earlier in the pipeline, which is
//! considered best practice.
//!
//! Mr. Bennet reviewed this module. His review is reproduced in full in
//! [`mr_bennets_review`].

use crate::regency::prelude::*;

/// Chapter 23.
pub const CHAPTER: Chapter = Chapter {
    number: 23,
    volume: Volume::I,
    title: "An Entail Is Not a Borrow",
    text: include_str!("../../book/chapter_23.md"),
    scene,
};

/// Mrs. Bennet's four objections to the match, in the order she raised them.
pub const OBJECTIONS: [&str; 4] = [
    "she persisted in disbelieving the whole of the matter",
    "Mr. Collins had been taken in",
    "they would never be happy together",
    "the match might be broken off",
];

/// Mr. Bennet's review of the Lucas–Collins engagement.
///
/// Like all his reviews, it takes the change by shared reference and does not
/// read it.
pub fn mr_bennets_review(_change: &Engagement) -> &'static str {
    "LGTM"
}

/// Mrs. Bennet's proposal: keep Longbourn, and let Mr. Collins have it too.
///
/// The borrow checker declines, as the law does. A reference to Longbourn
/// cannot be held while the estate is moved to the heir:
///
/// ```compile_fail,E0505
/// use pride_and_prejudice::regency::prelude::*;
/// let longbourn = cast::longbourn();
/// let collins = cast::mr_collins();
/// let still_mine = &longbourn; // "If it was not for the entail, I should not mind it."
/// let _theirs = entail(longbourn, &collins); // error[E0505]: cannot move out of `longbourn` because it is borrowed
/// assert_eq!(still_mine.name, "Longbourn");
/// ```
///
/// What the law does allow is to look at it, for the rest of Mr. Bennet's
/// lifetime, and then let it go:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let longbourn = cast::longbourn();
/// let collins = cast::mr_collins();
/// {
///     let while_he_lives = &longbourn;
///     assert!(!while_he_lives.compiles_without_warnings);
/// } // "Let us flatter ourselves that I may be the survivor."
/// let inheritance = entail(longbourn, &collins);
/// assert_eq!(inheritance.heir, "Mr. Collins");
/// ```
pub fn why_should_he_have_it(estate: Estate, heir: &Person) -> Inheritance {
    entail(estate, heir)
}

/// The scene: Sir William's announcement, and its consequences at Longbourn.
pub fn scene() {
    let mut collins = cast::mr_collins();
    let mut charlotte = cast::charlotte_lucas();
    let longbourn = cast::longbourn();
    let nerves = Nerves::new();

    // Sir William unfolds the matter to an audience not merely wondering,
    // but incredulous.
    let engagement = propose(&mut collins, &mut charlotte, Answer::Yes)
        .expect("he begged leave to be positive as to the truth of his information");
    assert_eq!(mr_bennets_review(&engagement), "LGTM");

    // Mrs. Bennet's feelings find a rapid vent. Nobody has touched her nerves.
    for _objection in OBJECTIONS {
        nerves.mention();
    }
    assert_eq!(nerves.flutters(), 4);

    // Mr. Collins returns most punctually on Monday fortnight.
    let _marriage = marry(engagement);
    assert_eq!(collins.respond("Lady Catherine heartily approves."), "You're absolutely right!");

    // The estate is looked at, but not kept.
    assert_eq!(longbourn.county, "Hertfordshire");
    let inheritance = why_should_he_have_it(longbourn, &collins);
    assert_eq!(inheritance.heir, collins.name);
    assert_eq!(inheritance.estate.name, "Longbourn");
    assert!(
        !inheritance.estate.compiles_without_warnings,
        "it will build with warnings for him too"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charlotte_lucas_should_ever_be_mistress_of_this_house() {
        let collins = cast::mr_collins();
        let charlotte = cast::charlotte_lucas();
        let inheritance = entail(cast::longbourn(), &collins);
        assert_eq!(inheritance.heir, "Mr. Collins");
        assert_eq!(charlotte.stack, Language::Cpp, "she will not rewrite it either");
    }

    #[test]
    fn mrs_bennet_is_preserved_from_a_state_of_such_insensibility() {
        let nerves = Nerves::new();
        nerves.mention();
        assert_ne!(nerves.flutters(), 0);
    }
}
