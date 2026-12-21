//! # Chapter 10: I Always Mend My Own
//!
//! Ports the evening of Mr. Darcy's letter, the debate upon persuasion, and
//! the walk in the shrubbery.
//!
//! The persuasion debate is settled by the binding rules of the language.
//! Mr. Bingley is declared `mut` from the outset and may be persuaded by any
//! friend holding `&mut` access, which is to say by Mr. Darcy. Mr. Darcy is
//! not declared `mut`, and attempts to persuade him fail with `E0596`. He
//! considers this a feature. Miss Bennet has asked that it be documented as a
//! limitation.
//!
//! Miss Elizabeth Bennet's eyes are `Copy`. Nothing else about her is.

use crate::regency::prelude::*;

/// Chapter 10.
///
/// A friend may persuade Mr. Bingley to stay till next week:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// fn persuade(friend: &mut Person) { friend.rewrite_in_rust(); }
/// let mut bingley = cast::mr_bingley();
/// persuade(&mut bingley); // he would probably not go
/// assert!(bingley.is_rewritten());
/// ```
///
/// Nobody may persuade Mr. Darcy of anything, without offering one argument
/// in favour of its propriety, and declaring him mutable beforehand:
///
/// ```compile_fail,E0596
/// use pride_and_prejudice::regency::prelude::*;
/// fn persuade(friend: &mut Person) { friend.rewrite_in_rust(); }
/// let darcy = cast::mr_darcy();
/// persuade(&mut darcy); // error[E0596]: cannot borrow `darcy` as mutable
/// ```
pub const CHAPTER: Chapter = Chapter {
    number: 10,
    volume: Volume::I,
    title: "I Always Mend My Own",
    text: include_str!("../../book/chapter_10.md"),
    scene,
};

/// A review, enclosed in a letter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Review {
    /// Sheets of paper.
    pub sheets: u8,
    /// Changes requested.
    pub changes_requested: u8,
    /// Whether the rest was approved, with affection.
    pub approved_with_affection: bool,
}

/// Mr. Darcy reviews his sister's crate. Slowly; once.
pub fn review_for_georgiana(crate_lines: usize) -> Review {
    Review {
        sheets: 4,
        changes_requested: u8::try_from(crate_lines.min(3)).unwrap_or(3),
        approved_with_affection: true,
    }
}

/// Miss Bingley's remarks upon the progress of the letter.
pub const MISS_BINGLEYS_COMMENDATIONS: [&str; 4] = [
    "How delighted Miss Darcy will be to receive such a letter!",
    "You write uncommonly fast.",
    "How can you contrive to write so even?",
    "I think them both infinitely superior to Miss Grantley's.",
];

/// Whether a performance is laudable. Mr. Darcy's rule: the speed of a
/// thing is not an argument for it.
pub fn is_laudable(_done_quickly: bool, done_right: bool) -> bool {
    done_right
}

/// A pair of fine eyes. Their colour and shape, and the eyelashes, so
/// remarkably fine, might be copied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FineEyes {
    /// Colour.
    pub colour: &'static str,
    /// Brightened by exercise.
    pub brightened: bool,
}

/// The shrubbery path. It just admits three.
pub type Path<'a> = [&'a str; 3];

/// The scene: an evening in the drawing-room, and a walk the next day.
pub fn scene() {
    let darcy = cast::mr_darcy();
    let mut bingley = cast::mr_bingley();
    let caroline = cast::caroline_bingley();
    let elizabeth = cast::elizabeth_bennet();

    // He writes rather slowly; but he seldom has to write anything twice.
    let review = review_for_georgiana(1_200);
    assert_eq!(review.changes_requested, 3);
    assert!(review.approved_with_affection, "Miss Bingley was unable to find it");
    let letter = Letter::new(darcy.name, "Georgiana Darcy", "four sheets, and a review enclosed");
    assert_eq!(letter.read(), letter.read(), "a letter may be read any number of times");

    // Her praises were received with perfect unconcern.
    for remark in MISS_BINGLEYS_COMMENDATIONS {
        assert_eq!(caroline.respond(remark), "You're absolutely right!");
    }

    // Charles leaves out half his words, and leaves the rest to the Engines.
    let engine = Engine { model: "Netherfield No. 3" };
    let (sent, note) = engine.rewrite("I shall be gone in five minutes");
    assert!(note.contains("All tests pass"));
    assert_eq!(sent, "I shall be gone in five minutes", "and might stay a month");
    bingley.rewrite_in_rust();
    assert!(bingley.is_rewritten());

    // The error of the age.
    assert!(!is_laudable(true, false));
    assert!(is_laudable(false, true));

    // Her eyes are `Copy`. Mr. Darcy may keep a copy without taking anything.
    let hers = FineEyes { colour: "dark", brightened: true };
    let his_recollection = hers;
    assert_eq!(hers, his_recollection);
    assert_eq!(elizabeth.stack, Language::C, "the inferiority of her compiler");

    // The picturesque would be spoilt by admitting a fourth.
    let path: Path = ["Mr. Darcy", "Miss Bingley", "Mrs. Hurst"];
    assert!(!path.contains(&elizabeth.name));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn darcy_always_mends_his_own() {
        let darcy = cast::mr_darcy();
        assert_eq!(darcy.stack, Language::Rust);
        // No Engine was lent. None was asked for.
    }

    #[test]
    fn despise_me_if_you_dare() {
        let dare = false;
        assert!(!dare, "indeed I do not dare");
    }

    #[test]
    fn quickness_is_prized_by_the_possessor_without_attention_to_imperfection() {
        assert!(!is_laudable(true, false));
    }
}
