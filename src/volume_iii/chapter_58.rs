//! # Chapter 58: It Compiles
//!
//! Ports the walk towards the Lucases, and the second proposal.
//!
//! This chapter closes the issue opened in [chapter 34], where the Hunsford
//! proposal failed to compile with `E0502`: Mr. Darcy could not be borrowed
//! mutably by [`propose`] while Elizabeth's [`Prejudice`] still held a shared
//! borrow of him. No change to [`propose`] was required to fix it. The
//! signature was right in April. Nothing in the prelude was patched; the
//! borrows were released by the parties who held them, which is the only
//! way borrows are ever released.
//!
//! [chapter 34]: crate::volume_ii::chapter_34

use crate::regency::prelude::*;

/// Chapter 58.
pub const CHAPTER: Chapter = Chapter {
    number: 58,
    volume: Volume::III,
    title: "It Compiles",
    text: include_str!("../../book/chapter_58.md"),
    scene,
};

/// What Elizabeth said at Hunsford, as remembered, word for word, by
/// Mr. Darcy for many months afterwards.
pub const HUNSFORD: &str = "had you behaved in a more gentlemanlike manner";

/// The second proposal.
///
/// Set this beside the `compile_fail,E0502` example in [chapter 34]. The
/// people are the same, and so are the function and its signature. What
/// has changed is that both borrows are given up before he speaks. It took
/// eight months.
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
///
/// let mut darcy = cast::mr_darcy();
/// let mut elizabeth = cast::elizabeth_bennet();
///
/// // Hunsford, last April (see chapter 34).
/// let pride = Pride::of(&darcy);
/// let prejudice = Prejudice::form(&darcy, "had you behaved in a more gentlemanlike manner");
///
/// // A letter. Pemberley. Lydia. An aunt.
/// prejudice.overcome(); // "how gradually all her former prejudices had been removed"
/// pride.humble();       // "By you, I was properly humbled."
///
/// // "If your feelings are still what they were last April, tell me so at once."
/// let engagement = propose(&mut darcy, &mut elizabeth, Answer::Yes);
/// assert!(engagement.is_ok());
///
/// let marriage = marry(engagement.unwrap());
/// assert_eq!(marriage.parties, ("Mr. Darcy", "Elizabeth Bennet"));
/// assert_eq!(elizabeth.heart().attached_to(), Some("Mr. Darcy"));
/// assert_eq!(darcy.heart().attached_to(), Some("Elizabeth Bennet"));
/// ```
///
/// Strictly, non-lexical lifetimes would have ended both borrows at their
/// last use without the two calls; the program would compile if the parties
/// merely stopped mentioning the matter. We consume them explicitly. Mr.
/// Darcy prefers that things be done properly, and Elizabeth would not have
/// it said that she had only stopped thinking of it.
///
/// An overcome prejudice is moved, and cannot be consulted again. Elizabeth
/// calls this her philosophy ("think only of the past as its remembrance
/// gives you pleasure"); the compiler calls it `E0382`:
///
/// ```compile_fail,E0382
/// use pride_and_prejudice::regency::prelude::*;
/// let darcy = cast::mr_darcy();
/// let prejudice = Prejudice::form(&darcy, "the last man in the world");
/// prejudice.overcome();
/// assert!(prejudice.still_held()); // error[E0382]: borrow of moved value: `prejudice`
/// ```
///
/// [chapter 34]: crate::volume_ii::chapter_34
pub fn second_proposal(darcy: &mut Person, elizabeth: &mut Person) -> Result<Engagement, Refusal> {
    // The signature is the whole of the argument. Whoever holds this `&mut`
    // holds no pride in him and no prejudice against him: the compiler has
    // already seen to it, at the call site, before a word is said.
    propose(darcy, elizabeth, Answer::Yes)
}

/// The scene: a walk, a resolution, and an answer.
pub fn scene() {
    let mut darcy = cast::mr_darcy();
    let mut elizabeth = cast::elizabeth_bennet();
    let lady_catherine = cast::lady_catherine();

    // Last April. Recorded for the history; it is not repeated.
    let april = Refusal { suitor: darcy.name, reason: HUNSFORD };
    assert_eq!(april.to_string(), format!("Mr. Darcy was refused: {HUNSFORD}"));

    // Her ladyship's report, delivered in London, "dwelling emphatically on
    // every expression". Its effect was exactly contrariwise.
    let intelligence = Letter::new(lady_catherine.name, darcy.name, "I am not.");
    assert_eq!(intelligence.read(), "I am not.", "it taught me to hope");

    // The letter of the spring, read many times; not burnt.
    let the_letter = Letter::new(darcy.name, elizabeth.name, "Be not alarmed, Madam");
    for _ in 0..12 {
        assert!(!the_letter.read().is_empty());
    }

    // Hunsford, in the old shape: both borrows held against the gentleman.
    let pride = Pride::of(&darcy);
    let prejudice = Prejudice::form(&darcy, HUNSFORD);
    assert!(pride.still_held() && prejudice.still_held());
    assert_eq!(prejudice.against.name, "Mr. Darcy");

    // "You taught me a lesson, hard indeed at first, but most advantageous."
    prejudice.overcome();
    pride.humble();

    // "My affections and wishes are unchanged."
    let engagement = second_proposal(&mut darcy, &mut elizabeth)
        .expect("one word from you will silence me on this subject for ever");
    let marriage = marry(engagement);

    assert_eq!(marriage.parties, ("Mr. Darcy", "Elizabeth Bennet"));
    assert!(darcy.heart().is_engaged() && elizabeth.heart().is_engaged());
    assert!(!darcy.is_single_man_of_good_fortune(), "no longer universally acknowledged");

    // They walked several miles and were too busy to know anything about it.
    assert_ne!(april.reason, "");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_compiles() {
        let mut darcy = cast::mr_darcy();
        let mut elizabeth = cast::elizabeth_bennet();
        let pride = Pride::of(&darcy);
        let prejudice = Prejudice::form(&darcy, HUNSFORD);
        prejudice.overcome();
        pride.humble();
        assert!(second_proposal(&mut darcy, &mut elizabeth).is_ok());
    }

    #[test]
    fn his_affections_and_wishes_are_unchanged() {
        let darcy = cast::mr_darcy();
        assert_eq!(darcy.fortune, Fortune::per_annum(10_000));
        assert_eq!(darcy.stack, Language::Rust);
    }

    #[test]
    fn lady_catherines_intervention_was_exactly_contrariwise() {
        let mut darcy = cast::mr_darcy();
        let mut elizabeth = cast::elizabeth_bennet();
        let her_ladyship = cast::lady_catherine();
        let her_report =
            Letter::new(her_ladyship.name, darcy.name, "I will make no promise of the kind.");
        assert!(her_report.read().contains("no promise"));
        let result = second_proposal(&mut darcy, &mut elizabeth);
        assert!(result.is_ok(), "it taught me to hope");
        let _ = result.map(marry);
    }

    #[test]
    fn the_letter_was_not_burnt() {
        let letter = Letter::new("Mr. Darcy", "Elizabeth Bennet", "Be not alarmed, Madam");
        assert_eq!(letter.read(), letter.read());
    }
}
