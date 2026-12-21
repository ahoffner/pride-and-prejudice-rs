//! # Chapter 34: It Will Not Compile
//!
//! Ports the Hunsford proposal.
//!
//! In the legacy implementation a gentleman could make an offer of his hand
//! while the lady held a settled and well-documented prejudice against him,
//! and the inconsistency was discovered only at runtime, in the parlour, at
//! considerable cost to both parties. The port moves this failure to
//! compile time. [`Prejudice`] holds a shared borrow of the person it is
//! formed against; [`propose`] requires `&mut` access to the suitor. The two
//! cannot overlap, and the compiler says so in terms which Mr. Darcy, to
//! his credit, accepted at once, and which Elizabeth thought rather mild.
//!
//! The scene does compile, for a reason the reviewers found instructive:
//! her answer had been decided before he finished speaking.

use crate::regency::prelude::*;

/// Chapter 34.
pub const CHAPTER: Chapter = Chapter {
    number: 34,
    volume: Volume::II,
    title: "It Will Not Compile",
    text: include_str!("../../book/chapter_34.md"),
    scene,
};

/// The family obstacles which had always opposed to inclination, as Mr.
/// Darcy dwelt on them, with a warmth which seemed due to the consequence
/// he was wounding.
pub const SCRUPLES: [&str; 4] = [
    "Longbourn is written in C, of the oldest and least defined kind",
    "Longbourn builds with warnings, and nobody means to fix them",
    "an uncle who is a country attorney",
    "an uncle in Cheapside, whose Rust was adopted merely because it worked",
];

/// What she charged him with, in the order she charged it.
pub const CHARGES: [&str; 2] = [
    "the means of ruining, perhaps for ever, the happiness of a most beloved sister",
    "withheld the maintainership designed for Mr. Wickham",
];

/// The answer.
pub const HAD_YOU_BEHAVED: &str = "had you behaved in a more gentlemanlike manner";

/// The verdict.
pub const THE_LAST_MAN: &str =
    "the last man in the world whom I could ever be prevailed on to marry";

/// "In vain I have struggled. It will not compile."
///
/// Mr. Darcy may not take `&mut darcy` to make his offer while Elizabeth's
/// prejudice against him is still alive and still to be consulted. He tried.
///
/// ```compile_fail,E0502
/// use pride_and_prejudice::regency::prelude::*;
/// let mut darcy = cast::mr_darcy();
/// let mut elizabeth = cast::elizabeth_bennet();
/// let pride = Pride::of(&darcy);
/// let prejudice = Prejudice::form(&darcy, "your arrogance, your conceit");
/// let _ = propose(&mut darcy, &mut elizabeth, Answer::Yes);
/// assert!(prejudice.still_held()); // and it was
/// assert!(pride.still_held());     // and so was his
/// ```
///
/// The compiler's complaint, which he received with no less resentment than
/// surprise:
///
/// ```text
/// error[E0502]: cannot borrow `darcy` as mutable because it is also borrowed as immutable
///   |
/// 4 | let pride = Pride::of(&darcy);
///   |                       ------ immutable borrow occurs here
/// 5 | let prejudice = Prejudice::form(&darcy, "your arrogance, your conceit");
/// 6 | let _ = propose(&mut darcy, &mut elizabeth, Answer::Yes);
///   |                 ^^^^^^^^^^ mutable borrow occurs here
/// 7 | assert!(prejudice.still_held()); // and it was
/// 8 | assert!(pride.still_held());     // and so was his
///   |         ----- immutable borrow later used here
/// ```
///
/// The reviewers draw attention to the compiler's choice of witness. Two
/// shared borrows of Mr. Darcy were alive when he made his offer, hers and
/// his own, and the one it underlined was his pride.
///
/// Note too that the error is raised against `darcy`, and not against
/// `elizabeth`. It was his to fix. The fix, when it comes in Chapter 58,
/// is two lines, `prejudice.overcome();` and `pride.humble();`, taken
/// before the proposal instead of after it. Nothing else changes. It
/// compiles then.
///
/// Nor will it help him to bring the lady's answer with him, if the answer
/// is read out of the prejudice while he is still speaking:
///
/// ```compile_fail,E0502
/// use pride_and_prejudice::regency::prelude::*;
/// let mut darcy = cast::mr_darcy();
/// let mut elizabeth = cast::elizabeth_bennet();
/// let prejudice = Prejudice::form(&darcy, "your selfish disdain of the feelings of others");
/// let _ = propose(&mut darcy, &mut elizabeth, Answer::No(prejudice.grounds));
/// ```
pub fn in_vain_i_have_struggled() -> &'static str {
    "My feelings will not be repressed."
}

/// The scene: Mr. Darcy walks into the room.
///
/// The proposal compiles only because her prejudice has already been
/// consulted, in full, before he takes `&mut` of himself to make it. Under
/// non-lexical lifetimes a borrow ends at its last use, and her intentions,
/// as the chapter observes, "did not vary for an instant."
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let mut darcy = cast::mr_darcy();
/// let mut elizabeth = cast::elizabeth_bennet();
/// let prejudice = Prejudice::form(&darcy, "the last man in the world");
/// let answer = Answer::No(prejudice.grounds); // decided; the borrow ends here
/// let refusal = propose(&mut darcy, &mut elizabeth, answer).unwrap_err();
/// assert_eq!(refusal.to_string(), "Mr. Darcy was refused: the last man in the world");
/// ```
pub fn scene() {
    let mut darcy = cast::mr_darcy();
    let mut elizabeth = cast::elizabeth_bennet();

    // Jane's letters, re-read as one reads a log after the failure is known.
    let jane_writes = Letter::new("Jane Bennet", elizabeth.name, "I am quite well.");
    for _ in 0..3 {
        assert!(!jane_writes.read().contains("unhappy"), "no actual complaint");
    }

    // Her opinion, decided "from the very beginning".
    let prejudice = Prejudice::form(&darcy, HAD_YOU_BEHAVED);
    assert!(prejudice.still_held());
    assert!(darcy.fortune.is_large(), "the compliment of such a man's affection");
    let answer = Answer::No(prejudice.grounds);

    // He spoke well; but he was not more eloquent on the subject of
    // tenderness than of pride.
    let pride = Pride::of(&darcy);
    assert!(pride.still_held(), "natural and just");
    let feelings = in_vain_i_have_struggled();
    assert!(feelings.ends_with("repressed."));
    assert!(SCRUPLES.iter().any(|s| s.contains("warnings")), "he knew the number");
    assert!(SCRUPLES.iter().any(|s| s.contains("Cheapside")));

    // His countenance expressed real security.
    let expected = Answer::Yes;
    assert_ne!(answer, expected);

    let refusal = propose(&mut darcy, &mut elizabeth, answer)
        .expect_err("he had no doubt of a favourable answer");
    assert_eq!(refusal.suitor, "Mr. Darcy");
    assert_eq!(refusal.reason, HAD_YOU_BEHAVED);
    assert!(!darcy.heart().is_engaged());
    assert!(!elizabeth.heart().is_engaged());

    // Her charges, and then the verdict. The borrow is renewed at once.
    let dislike = Prejudice::form(&darcy, THE_LAST_MAN);
    assert_eq!(CHARGES.len(), 2);
    assert!(dislike.still_held(), "so immovable a dislike");

    // "You have said quite enough, madam." He did not slam the door.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_will_not_do() {
        let mut darcy = cast::mr_darcy();
        let mut elizabeth = cast::elizabeth_bennet();
        let result = propose(&mut darcy, &mut elizabeth, Answer::No(THE_LAST_MAN));
        assert!(result.is_err());
    }

    #[test]
    fn the_scruples_were_natural_and_just_by_his_own_account() {
        assert_eq!(SCRUPLES.len(), 4);
        assert!(SCRUPLES.iter().all(|s| !s.contains("Elizabeth")));
    }

    #[test]
    fn the_mode_of_declaration_spared_her_concern() {
        let refusal = Refusal { suitor: "Mr. Darcy", reason: HAD_YOU_BEHAVED };
        assert!(refusal.to_string().contains("gentlemanlike"));
    }

    #[test]
    fn disguise_of_every_sort_is_his_abhorrence() {
        // He does not suppress a warning. There is no `#[allow]` in this
        // module, and clippy runs with `-D warnings`.
        assert!(cast::pemberley().compiles_without_warnings);
    }
}
