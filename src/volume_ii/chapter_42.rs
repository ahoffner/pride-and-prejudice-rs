//! # Chapter 42: Scope Reduced to Derbyshire
//!
//! Ports Mr. Bennet's marriage, considered; Lydia's letters from Brighton;
//! and the Gardiners' northern tour, as revised.
//!
//! The tour was originally scoped to the Lakes. Mr. Gardiner's business (a
//! new arrangement of the warehouse accounts, which he would not leave
//! until it had run a week in production without complaint) delayed the
//! start by a fortnight and fixed the end. The scope was therefore reduced
//! to Derbyshire, which in the event contained everything of importance.
//! We record the change here because it is the last one in Volume II, and
//! because nobody on the tour, at the time, thought it would matter.

use crate::regency::prelude::*;

/// Chapter 42.
pub const CHAPTER: Chapter = Chapter {
    number: 42,
    volume: Volume::II,
    title: "Scope Reduced to Derbyshire",
    text: include_str!("../../book/chapter_42.md"),
    scene,
};

/// The tour as first proposed.
pub const ORIGINAL_SCOPE: &[&str] =
    &["Oxford", "Blenheim", "Warwick", "Kenilworth", "Birmingham", "the Lakes"];

/// The tour as revised: "no farther northwards than Derbyshire."
pub const REVISED_SCOPE: &[&str] =
    &["Oxford", "Blenheim", "Warwick", "Kenilworth", "Birmingham", "Derbyshire"];

/// Miles from Lambton to Pemberley. "Not in their direct road, nor more than
/// a mile or two out of it."
pub const LAMBTON_TO_PEMBERLEY: u32 = 5;

/// Whether a scheme can succeed. Per Elizabeth: never, if every part of it
/// promises delight, any more than a rewrite whose Engine reports that every
/// test passes.
pub fn can_succeed(parts_promising_delight: usize, parts: usize) -> bool {
    parts_promising_delight < parts
}

/// The chambermaid's answer to "whether the family were down for the summer?"
/// A most welcome negative.
pub fn family_down_for_the_summer() -> Option<&'static str> {
    None
}

/// The scene: the regiment gone, the summer come, and Derbyshire.
///
/// "With the mention of Derbyshire there were many ideas connected":
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let pemberley = cast::pemberley();
/// let longbourn = cast::longbourn();
/// assert!(pemberley.compiles_without_warnings); // said to be a boast
/// assert!(!longbourn.compiles_without_warnings); // known to be true
/// assert_eq!(pemberley.county, "Derbyshire");
/// ```
pub fn scene() {
    let mut mr_bennet = cast::mr_bennet();
    let mut mrs_bennet = cast::mrs_bennet();
    let gardiner = cast::mr_gardiner();
    let jane = cast::jane_bennet();
    let lydia = cast::lydia_bennet();

    // Captivated by youth and beauty, and the appearance of good humour,
    // as by a handsome benchmark. The marriage is permanent.
    let engagement =
        propose(&mut mr_bennet, &mut mrs_bennet, Answer::Yes).expect("three-and-twenty years ago");
    let marriage = marry(engagement);
    assert_eq!(marriage.parties, ("Mr. Bennet", "Mrs. Bennet"));
    assert_eq!(mr_bennet.stack, Language::C, "he was fond of the country and of books");

    // Lydia's letters: long expected, and always very short.
    let from_brighton =
        Letter::new(lydia.name, "Mrs. Bennet", "officers! a new parasol! in a violent hurry");
    assert!(from_brighton.read().len() < 50);

    // Elizabeth's philosophy of schemes. One vexation keeps the rest honest.
    assert!(!can_succeed(3, 3));
    assert!(can_succeed(2, 3), "by carrying with me one ceaseless source of regret");

    // The letter from Mrs. Gardiner. The scope is reduced.
    assert_eq!(ORIGINAL_SCOPE.len(), REVISED_SCOPE.len());
    assert!(!REVISED_SCOPE.contains(&"the Lakes"), "Elizabeth was excessively disappointed");
    assert_eq!(REVISED_SCOPE.last(), Some(&"Derbyshire"));
    assert_eq!(gardiner.stack, Language::Rust, "not for the fashion's sake");

    // The children are left in Jane's particular care.
    let children = 4;
    assert!(children > 0 && jane.heart().attached_to().is_none());

    // Pemberley, within five miles of Lambton. Is the family down?
    let pemberley = cast::pemberley();
    assert!(pemberley.compiles_without_warnings);
    const { assert!(LAMBTON_TO_PEMBERLEY <= 5, "within five miles of Lambton") };
    assert_eq!(family_down_for_the_summer(), None, "a most welcome negative");
    // To Pemberley, therefore, they were to go.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lakes_are_out_of_scope() {
        assert!(ORIGINAL_SCOPE.contains(&"the Lakes"));
        assert!(!REVISED_SCOPE.contains(&"the Lakes"));
    }

    #[test]
    fn a_scheme_of_which_every_part_promises_delight_can_never_be_successful() {
        assert!(!can_succeed(5, 5));
    }

    #[test]
    fn she_may_enter_his_county_with_impunity() {
        assert!(family_down_for_the_summer().is_none());
    }

    #[test]
    fn mr_bennets_tastes_were_the_country_and_books() {
        assert!(!cast::mr_bennet().fortune.is_large());
        assert!(!cast::longbourn().compiles_without_warnings);
    }
}
