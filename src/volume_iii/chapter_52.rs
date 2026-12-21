//! # Chapter 52: A Fix With No Changelog Entry
//!
//! Documents, against the express wishes of its author, the fix applied in
//! London between Chapters 47 and 49.
//!
//! The vulnerability (one George Wickham) had been known to the Pemberley
//! maintainer for some years and patched locally, but never disclosed
//! upstream; every household that trusted the same dependency remained
//! exposed. The maintainer located the affected parties through a former
//! insider, paid down the outstanding debts, purchased a commission, and
//! asked that the change be shipped with no changelog entry and no credit.
//! Mr. Gardiner, who was obliged to merge it under his own name, has asked
//! us to record that he did not write it. We record it here. Please do not
//! tell anybody.

use crate::regency::prelude::*;

/// Chapter 52.
pub const CHAPTER: Chapter = Chapter {
    number: 52,
    volume: Volume::III,
    title: "A Fix With No Changelog Entry",
    text: include_str!("../../book/chapter_52.md"),
    scene,
};

/// Wickham's debts, "considerably more than a thousand pounds".
pub const DEBTS: u32 = 1_000 + 1;

/// Settled upon _her_, in addition to her own.
pub const SETTLED_ON_LYDIA: u32 = 1_000;

/// A change merged into the Bennet family's affairs.
///
/// The `author` field is private. The public record shows only who was
/// allowed the probable credit of it.
#[derive(Debug)]
pub struct Patch {
    author: &'static str,
    /// Whose name the change went out under. Sorely against the grain.
    pub credited_to: &'static str,
    /// The changelog entry. There is none, by request.
    pub changelog: Option<&'static str>,
    /// What it cost, in pounds, to whoever paid.
    pub cost: u32,
}

impl Patch {
    /// Ship the fix as Mr. Darcy required: every line his own, his name nowhere.
    pub fn unannounced(author: &'static str, credited_to: &'static str, cost: u32) -> Self {
        Patch { author, credited_to, changelog: None, cost }
    }

    /// Recover the true author from a letter that was meant to go no farther
    /// than yourself, or Jane at most.
    pub fn as_told_by_aunt(&self, letter: &Letter) -> Option<&'static str> {
        letter.read().contains(self.author).then_some(self.author)
    }
}

/// Wickham's account of the living.
///
/// # Safety
///
/// The caller must not quarrel about the past. The account has never been
/// audited and was, at best, left conditionally only, and at the will of
/// the present patron. It contains no unsound operations whatever, which
/// is more than can be said for the man.
pub unsafe fn wickhams_account() -> &'static str {
    "the maintainership which old Mr. Darcy as good as promised me"
}

/// The scene: Mrs. Gardiner's letter, and a walk interrupted.
///
/// Wickham was never given mutable access to Pemberley. He says it was
/// promised; the declaration says otherwise:
///
/// ```compile_fail,E0596
/// use pride_and_prejudice::regency::prelude::*;
/// let pemberley = cast::pemberley();
/// let wickham = cast::mr_wickham();
/// assert_eq!(wickham.name, "Mr. Wickham");
/// // "It is the living which I ought to have had."
/// let living: &mut Estate = &mut pemberley;
/// // error[E0596]: cannot borrow `pemberley` as mutable, as it is not declared as mutable
/// living.compiles_without_warnings = false;
/// ```
///
/// Elizabeth's pride, long held in herself, is now held in him:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let darcy = cast::mr_darcy();
/// let proud = Pride::of(&darcy);
/// assert!(proud.still_held());
/// assert_eq!(proud.of.name, "Mr. Darcy");
/// ```
pub fn scene() {
    let darcy = cast::mr_darcy();
    let gardiner = cast::mr_gardiner();
    let wickham = cast::mr_wickham();
    let pemberley = cast::pemberley();

    let aunts_letter = Letter::new(
        "Mrs. Gardiner",
        "Elizabeth Bennet",
        "Mr. Darcy called, and was shut up with him several hours. \
         But, Lizzy, this must go no farther than yourself, or Jane at most.",
    );

    let patch = Patch::unannounced(darcy.name, gardiner.name, DEBTS + SETTLED_ON_LYDIA);
    assert_eq!(patch.changelog, None, "he would have no record of it anywhere");
    assert_eq!(patch.credited_to, "Mr. Gardiner", "borrowed feathers");
    assert!(patch.cost > 2_000);
    assert!(darcy.fortune.is_large(), "he had liberality, and the means of exercising it");

    // She read over her aunt's commendation of him again and again.
    for _ in 0..3 {
        assert_eq!(patch.as_told_by_aunt(&aunts_letter), Some("Mr. Darcy"));
    }

    // For herself she was humbled; but she was proud of him.
    let proud_of_him = Pride::of(&darcy);
    assert!(proud_of_him.still_held());

    // Pemberley remains exactly as it was: clean, and not Wickham's.
    assert!(pemberley.compiles_without_warnings);

    // SAFETY: "Come, Mr. Wickham, we are brother and sister, you know. Do
    // not let us quarrel about the past."
    let account = unsafe { wickhams_account() };
    assert!(account.contains("as good as promised"));
    assert_eq!(wickham.stack, Language::C, "never audited");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fix_shipped_without_a_changelog() {
        let p = Patch::unannounced("Mr. Darcy", "Mr. Gardiner", DEBTS);
        assert!(p.changelog.is_none());
    }

    #[test]
    fn mr_gardiner_did_not_write_it() {
        let p = Patch::unannounced("Mr. Darcy", "Mr. Gardiner", DEBTS);
        let letter =
            Letter::new("Mrs. Gardiner", "Elizabeth Bennet", "Mr. Darcy attended the wedding.");
        assert_ne!(p.as_told_by_aunt(&letter), Some(p.credited_to));
    }

    #[test]
    fn a_letter_without_his_name_reveals_nothing() {
        let p = Patch::unannounced("Mr. Darcy", "Mr. Gardiner", DEBTS);
        let lydia =
            Letter::new("Lydia", "Elizabeth Bennet", "I ought not to have said a word about it.");
        assert_eq!(p.as_told_by_aunt(&lydia), None);
    }
}
