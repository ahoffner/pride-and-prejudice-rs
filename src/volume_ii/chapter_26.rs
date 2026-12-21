//! # Chapter 26: Nobody Has Seen His Books
//!
//! Ports Mrs. Gardiner's caution, Charlotte's wedding, Jane's disappointment
//! in Grosvenor Street, and Mr. Wickham's transfer of his attentions to Miss
//! King.
//!
//! This chapter introduces the crate's first `unsafe` function,
//! [`offer_himself_as_maintainer`]. Its safety contract requires that the
//! maintainer has been audited. The single call site discharges that
//! obligation with a `// SAFETY:` comment sourced from Mr. Wickham. Reviewers
//! have noted that this is not how safety comments are meant to work, and the
//! note has been forwarded to Miss King, who has not replied.

use crate::regency::prelude::*;

/// Chapter 26.
pub const CHAPTER: Chapter = Chapter {
    number: 26,
    volume: Volume::II,
    title: "Nobody Has Seen His Books",
    text: include_str!("../../book/chapter_26.md"),
    scene,
};

/// Miss King's inheritance: ten thousand pounds, and her late grandfather's
/// estate, whose affairs are still to be put in order.
#[derive(Debug, Default)]
pub struct MissKingsEstate {
    /// Ten thousand pounds, suddenly acquired. Her most remarkable charm.
    pub pounds: u32,
    /// Who has commit access. Nobody, at first.
    pub maintainer: Option<&'static str>,
    /// How many tests the estate has. Mr. Wickham means to keep it so.
    pub tests: usize,
}

/// Grant a gentleman maintainership of an estate.
///
/// # Safety
///
/// The caller must ensure that the maintainer's books have been seen and
/// found in order by somebody other than the maintainer.
pub unsafe fn offer_himself_as_maintainer(estate: &mut MissKingsEstate, who: &'static str) {
    estate.maintainer = Some(who);
}

/// Mrs. Gardiner's test of any connexion: has anybody seen his books?
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let wickham = cast::mr_wickham();
/// let lizzy = cast::elizabeth_bennet();
/// // "An affection which the want of fortune would make so very imprudent."
/// assert!(!wickham.fortune.is_large());
/// assert!(!lizzy.fortune.is_large());
/// assert_eq!(wickham.stack, Language::C); // and never audited
/// ```
pub fn has_anybody_seen_his_books(man: &Person) -> bool {
    man.stack == Language::Rust && man.rank == Rank::Trade
}

/// The scene: a caution, a wedding, and a defection.
pub fn scene() {
    let wickham = cast::mr_wickham();
    let gardiner = cast::mr_gardiner();
    let mut collins = cast::mr_collins();
    let mut charlotte = cast::charlotte_lucas();

    // Mrs. Gardiner's caution, punctually and kindly given.
    assert!(!has_anybody_seen_his_books(&wickham));
    assert!(has_anybody_seen_his_books(&gardiner));

    // The wedding takes place on Thursday. Not Friday.
    let wedding =
        marry(propose(&mut collins, &mut charlotte, Answer::Yes).expect("settled in Ch. 22"));
    assert_eq!(wedding.parties.1, "Charlotte Lucas");

    // Jane calls in Grosvenor Street. Her last letter has, by some accident, been lost.
    let lost = Letter::new("Jane Bennet", "Caroline Bingley", "I am in town.");
    let reached_her: Option<&Letter> = None;
    assert!(reached_her.is_none() && !lost.read().is_empty());

    // Mr. Wickham is now the admirer of some one else.
    let mut miss_king = MissKingsEstate { pounds: 10_000, ..MissKingsEstate::default() };
    // SAFETY: Mr. Wickham assures Miss King that his books are in perfect order,
    // and that he would show them to her directly, except that Mr. Darcy has them.
    unsafe { offer_himself_as_maintainer(&mut miss_king, wickham.name) };
    assert_eq!(miss_king.maintainer, Some("Mr. Wickham"));
    assert_eq!(miss_king.tests, 0, "tests are so very disagreeable");
    assert!(miss_king.pounds >= 10_000, "the most remarkable charm of the young lady");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handsome_young_men_must_have_something_to_live_on_as_well_as_the_plain() {
        assert!(!cast::mr_wickham().fortune.is_large());
    }

    #[test]
    fn elizabeth_was_never_much_in_love() {
        // Her feelings are not only cordial towards him; they are even
        // impartial towards Miss King.
        let lizzy = cast::elizabeth_bennet();
        assert!(!lizzy.heart().is_engaged());
    }
}
