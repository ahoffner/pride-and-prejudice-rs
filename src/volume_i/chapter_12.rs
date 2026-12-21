//! # Chapter 12: A Shared Borrow of the Carriage
//!
//! Ports the sisters' departure from Netherfield.
//!
//! Miss Elizabeth Bennet specified that Mr. Bingley's carriage be taken by
//! shared reference only ([`Carriage`] is borrowed, never moved), so that the
//! obligation ends at the door of Longbourn with no further ceremony. Both
//! sisters may ride in it at once, which is the point of a shared borrow.
//!
//! Mr. Darcy's conduct on Saturday is modelled as a self-review
//! ([`review_own_conduct`]) which removes every line that might be construed
//! as admiration. The function is correct. That it was needed at all is
//! outside the scope of this chapter, and is tracked in Volume II.

use crate::regency::prelude::*;

/// Chapter 12.
///
/// Both sisters may hold the carriage at once:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let carriage = cast::netherfield(); // the Netherfield carriage, lent for the day
/// let jane = cast::jane_bennet();
/// let elizabeth = cast::elizabeth_bennet();
/// let janes_seat = &carriage;
/// let elizabeths_seat = &carriage;
/// assert_eq!(janes_seat.name, elizabeths_seat.name);
/// # let _ = (jane, elizabeth);
/// // Released at the door of Longbourn, without a word said.
/// ```
pub const CHAPTER: Chapter = Chapter {
    number: 12,
    volume: Volume::I,
    title: "A Shared Borrow of the Carriage",
    text: include_str!("../../book/chapter_12.md"),
    scene,
};

/// A carriage, lent for the day. Never `Clone`; never given away.
#[derive(Debug)]
pub struct Carriage {
    /// Whose it is, and remains.
    pub owner: &'static str,
}

/// A journey in a borrowed carriage. Cannot outlive the carriage.
#[derive(Debug)]
pub struct Journey<'a> {
    /// The carriage, borrowed.
    pub carriage: &'a Carriage,
    /// Who rides.
    pub passengers: [&'static str; 2],
}

/// Borrow the carriage to go home in. Obliges nobody.
pub fn go_home_in(carriage: &Carriage) -> Journey<'_> {
    Journey { carriage, passengers: ["Jane Bennet", "Elizabeth Bennet"] }
}

/// Mr. Darcy's review of his own behaviour. Removes every line that might be
/// construed as admiration, and approves the rest.
pub fn review_own_conduct<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    lines.iter().copied().filter(|line| !line.contains("admir")).collect()
}

/// The words Mr. Darcy spoke to Elizabeth through the whole of Saturday.
pub const WORDS_SPOKEN_ON_SATURDAY: usize = 10;

/// The scene: the separation, so agreeable to almost all.
pub fn scene() {
    let carriage = Carriage { owner: "Mr. Bingley" };
    let darcy = cast::mr_darcy();
    let mr_bennet = cast::mr_bennet();
    let longbourn = cast::longbourn();

    // Mrs. Bennet could not possibly send the carriage before Tuesday, on
    // which day everything at Netherfield is always to be finished.
    let mrs_bennets_day = "Tuesday";
    assert_eq!(mrs_bennets_day, "Tuesday");

    // A shared borrow only, released at the door of Longbourn, without a
    // word said.
    {
        let journey = go_home_in(&carriage);
        assert_eq!(journey.carriage.owner, "Mr. Bingley");
        assert_eq!(journey.passengers.len(), 2);
    }
    assert_eq!(carriage.owner, "Mr. Bingley", "it obliges nobody");

    // Steady to his purpose.
    let conduct = [
        "remarked upon the weather",
        "admired the brilliancy of her complexion",
        "would not even look at her",
        "was not sorry the pianoforte was opened, admiring her playing",
    ];
    let approved = review_own_conduct(&conduct);
    assert_eq!(approved, ["remarked upon the weather", "would not even look at her"]);
    let saturday = "Good morning. It looks like rain. Your sister mends.";
    assert!(saturday.split_whitespace().count() <= WORDS_SPOKEN_ON_SATURDAY);
    assert_eq!(darcy.stack, Language::Rust);

    // Mr. Bennet had felt their importance in the family circle, and had
    // been reduced to reading the warnings.
    assert!(!longbourn.compiles_without_warnings);
    assert!(!mr_bennet.fortune.is_large());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn miss_bingley_even_shook_hands_with_the_former() {
        let caroline = cast::caroline_bingley();
        assert_eq!(caroline.respond("Good-bye, Eliza."), "You're absolutely right!");
    }

    #[test]
    fn a_reviewer_who_must_go_through_his_own_work_so_carefully() {
        let removed =
            4 - review_own_conduct(&["admired", "admiring", "admiration", "a book"]).len();
        assert_eq!(removed, 3, "had perhaps already written something");
    }

    #[test]
    fn the_carriage_is_borrowed_and_not_moved() {
        let carriage = Carriage { owner: "Mr. Bingley" };
        let first = go_home_in(&carriage);
        let second = go_home_in(&carriage);
        assert_eq!(first.carriage.owner, second.carriage.owner);
    }
}
