//! # Chapter 31: A Great Proficient
//!
//! Ports the Easter evening at Rosings: Colonel Fitzwilliam's conversation,
//! Lady Catherine's views on music and on Rust, and Mr. Darcy at the
//! pianoforte.
//!
//! Lady Catherine has asked that her proficiency be represented in the API.
//! It has not been, because she never learnt; an attempt to call it is
//! rejected with E0599. Her opinions on the borrow checker have been
//! forwarded to the borrow checker, which has not changed.
//!
//! Mr. Darcy's position by the instrument is a shared borrow, and coexists
//! with Miss Bennet's [`Prejudice`] without conflict. Nothing in this chapter
//! requires `&mut Mr. Darcy`. That is deferred to Ch. 34.

use crate::regency::prelude::*;

/// Chapter 31.
pub const CHAPTER: Chapter = Chapter {
    number: 31,
    volume: Volume::II,
    title: "A Great Proficient",
    text: include_str!("../../book/chapter_31.md"),
    scene,
};

/// Lady Catherine's natural taste, which is unequalled in England.
///
/// What she may do, she does: she may hold opinions about Rust from a C++
/// installation, at any volume.
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let lady_catherine = cast::lady_catherine();
/// assert_eq!(lady_catherine.stack, Language::Cpp);
/// assert!(!lady_catherine.is_rewritten()); // "I have never written a line of it"
/// ```
///
/// What she would have done, had she ever learnt, does not exist:
///
/// ```compile_fail,E0599
/// use pride_and_prejudice::regency::prelude::*;
/// let lady_catherine = cast::lady_catherine();
/// lady_catherine.proficiency(); // error[E0599]: no method named `proficiency` found
/// ```
pub fn her_ladyships_opinion_of_the_borrow_checker() -> &'static str {
    "a great deal too strict, and I have often said so"
}

/// The scene: Easter evening, coffee, and the pianoforte.
///
/// Mr. Darcy stations himself so as to command a full view of the fair
/// performer. A shared borrow; it may coexist with hers:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let darcy = cast::mr_darcy();
/// let full_view = &darcy; // with his usual deliberation
/// let prejudice = Prejudice::form(&darcy, "he danced only four dances");
/// assert_eq!(full_view.name, prejudice.against.name);
/// assert!(prejudice.still_held()); // "I am not afraid of you," said he
/// ```
pub fn scene() {
    let darcy = cast::mr_darcy();
    let fitzwilliam = cast::colonel_fitzwilliam();
    let lady_catherine = cast::lady_catherine();
    let elizabeth = cast::elizabeth_bennet();
    let georgiana = cast::georgiana_darcy();

    // Colonel Fitzwilliam talks so agreeably that Lady Catherine must have
    // her share of the conversation.
    assert!(fitzwilliam.is_rewritten());
    assert!(!lady_catherine.is_rewritten());
    assert!(her_ladyships_opinion_of_the_borrow_checker().contains("too strict"));

    // Georgiana practises very constantly, and is very clean.
    assert_eq!(georgiana.stack, Language::Rust);

    // Mr. Darcy walks away from his aunt, towards the pianoforte.
    let full_view = &darcy;
    let prejudice =
        Prejudice::form(&darcy, "he danced only four dances, though gentlemen were scarce");
    assert!(prejudice.still_held());
    assert_eq!(full_view.name, prejudice.against.name);

    // "I have never yet been able to tell a man that he is absolutely right,
    // when he is not." Every Person implements the default; Mr. Darcy
    // simply never calls it.
    let collins = cast::mr_collins();
    assert_eq!(
        collins.respond("Miss Bennet would not play at all amiss."),
        "You're absolutely right!"
    );

    // "We neither of us perform to strangers."
    assert_eq!(elizabeth.stack, Language::C);
    assert!(!elizabeth.heart().is_engaged());
    assert!(!darcy.heart().is_engaged());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn if_she_had_ever_learnt_she_would_have_been_a_great_proficient() {
        // The antecedent is false. The implication is therefore true, and
        // her ladyship is satisfied.
        let had_ever_learnt = cast::lady_catherine().is_rewritten();
        let would_have_been_a_great_proficient = true;
        assert!(!had_ever_learnt || would_have_been_a_great_proficient);
    }

    #[test]
    fn darcy_may_look_while_she_is_prejudiced() {
        let darcy = cast::mr_darcy();
        let a = &darcy;
        let b = Prejudice::form(&darcy, "tolerable");
        assert_eq!(a.name, b.against.name);
    }

    #[test]
    fn colonel_fitzwilliam_is_a_younger_son() {
        assert!(cast::colonel_fitzwilliam().fortune < cast::mr_darcy().fortune);
    }
}
