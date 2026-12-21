//! # Chapter 33: A Prodigious Deal of Care
//!
//! Ports Colonel Fitzwilliam's walk with Elizabeth in the park, and his
//! account of how his cousin "saved a friend from the inconveniences of a
//! most imprudent marriage."
//!
//! In the legacy implementation Mr. Darcy's care of Mr. Bingley was an
//! informal arrangement, enforced by persuasion. We model it precisely as
//! what it was: an exclusive borrow of Mr. Bingley, held by Mr. Darcy for
//! the duration of the London season. While it is held, nobody else may
//! take `&mut bingley`, and in particular Mr. Bingley may not [`propose`].
//! The borrow checker accepted this design at once. Elizabeth did not.

use crate::regency::prelude::*;

/// Chapter 33.
pub const CHAPTER: Chapter = Chapter {
    number: 33,
    volume: Volume::II,
    title: "A Prodigious Deal of Care",
    text: include_str!("../../book/chapter_33.md"),
    scene,
};

/// Miss Darcy's guardians are her two required reviewers.
pub const REQUIRED_REVIEWERS: u8 = 2;

/// "What is the usual price of an earl's younger son?" Fifty thousand
/// pounds, in the funds at five per cent, expressed (as fortunes are) per
/// annum.
pub const PRICE_OF_A_YOUNGER_SON: Fortune = Fortune::per_annum(50_000 / 20);

/// Whether a younger son may marry where he likes. He may, where he likes
/// a woman of fortune, "which I think they very often do."
pub fn younger_son_may_marry(lady: &Person) -> bool {
    lady.fortune >= PRICE_OF_A_YOUNGER_SON
}

/// The very strong objections against the lady, as Elizabeth reconstructs
/// them, in descending order of their weight with Mr. Darcy.
pub const OBJECTIONS: [&str; 3] = [
    "one uncle who was a country attorney",
    "another who was in business in London",
    "a father whose estate builds with warnings",
];

/// The scene: a walk in the park, and a circumstance which Darcy could not
/// wish to be generally known.
///
/// Mr. Darcy "takes a prodigious deal of care" of Mr. Bingley. While that
/// care is held, Mr. Bingley cannot be borrowed for any other purpose,
/// least of all for proposing to Jane:
///
/// ```compile_fail,E0499
/// use pride_and_prejudice::regency::prelude::*;
/// let mut bingley = cast::mr_bingley();
/// let mut jane = cast::jane_bennet();
/// let care = &mut bingley; // taken in our journey hither
/// let _ = propose(&mut bingley, &mut jane, Answer::Yes);
/// care.rewrite_in_rust(); // error[E0499]: cannot borrow `bingley` as mutable more than once at a time
/// ```
pub fn scene() {
    let darcy = cast::mr_darcy();
    let mut bingley = cast::mr_bingley();
    let jane = cast::jane_bennet();
    let fitzwilliam = cast::colonel_fitzwilliam();
    let georgiana = cast::georgiana_darcy();

    // Jane's last letter, read in the park. Not written in spirits.
    let letter = Letter::new(jane.name, "Elizabeth Bennet", "I am quite well. ");
    assert!(letter.read().starts_with("I am quite well"), "she was not");

    // Darcy's care: an exclusive borrow, held all winter. Bingley does
    // whatever he is told while it lasts, including move to London.
    {
        let care = &mut bingley;
        care.rewrite_in_rust();
    }
    assert!(bingley.is_rewritten());
    assert!(!bingley.heart().is_engaged(), "saved from an imprudent marriage");
    assert!(!jane.heart().is_engaged());

    // Younger sons cannot marry where they like.
    assert!(!younger_son_may_marry(&cast::elizabeth_bennet()));
    assert!(!younger_son_may_marry(&georgiana), "and he is her guardian besides");
    assert!(!fitzwilliam.fortune.is_large());

    // Two required reviewers on Miss Darcy. Mrs. Hurst and Miss Bingley
    // are not among them, whatever they may think.
    let approvals = [darcy.name, fitzwilliam.name];
    assert_eq!(approvals.len(), usize::from(REQUIRED_REVIEWERS));

    // "Why was he to be the judge?"
    let indignation = Prejudice::form(&darcy, "his pride and caprice were the cause");
    assert_eq!(OBJECTIONS.len(), 3);
    assert!(OBJECTIONS.iter().all(|o| !o.contains("Jane")), "to Jane herself, none");
    assert!(indignation.still_held());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fifty_thousand_pounds_is_two_thousand_five_hundred_a_year() {
        assert_eq!(PRICE_OF_A_YOUNGER_SON, Fortune::per_annum(2_500));
    }

    #[test]
    fn younger_sons_like_women_of_fortune() {
        assert!(younger_son_may_marry(&cast::lady_catherine()));
    }

    #[test]
    fn there_could_be_no_objection_to_jane_herself() {
        assert!(!OBJECTIONS.iter().any(|o| o.contains("Jane")));
    }

    #[test]
    fn mr_bennet_is_one_of_the_objections() {
        assert!(!cast::longbourn().compiles_without_warnings);
        assert!(OBJECTIONS.iter().any(|o| o.contains("warnings")));
    }
}
