//! # Chapter 49: A Lifetime, However Regrettable
//!
//! Resolves the dangling reference reported in Chapters 46–47.
//!
//! The legacy implementation left Lydia held by a man who had never
//! declared for how long. Mr. Gardiner's fix (sent by express, reviewed by
//! himself line by line) does not remove the reference, which was judged
//! impossible; it gives it an owner. The owner is Wickham. We considered
//! alternatives and found none that compiled. Downstream consumers should
//! note that Lydia's lifetime is now bound to her husband's for the
//! remainder of the novel and, regrettably, beyond it.

use crate::regency::prelude::*;

/// Chapter 49.
pub const CHAPTER: Chapter = Chapter {
    number: 49,
    volume: Volume::III,
    title: "A Lifetime, However Regrettable",
    text: include_str!("../../book/chapter_49.md"),
    scene,
};

/// One hundred pounds per annum during Mr. Bennet's life.
pub const ALLOWANCE: Fortune = Fortune::per_annum(100);

/// Fifty after he is gone.
pub const ALLOWANCE_AFTER: Fortune = Fortune::per_annum(50);

/// The sum Mr. Bennet supposes was actually required, in pounds.
pub const WHAT_WICKHAM_IS_A_FOOL_TO_TAKE_LESS_THAN: u32 = 10_000;

/// The settlement, as proposed by Mr. Gardiner.
///
/// Lydia's position is expressed as a borrow of her husband. The lifetime
/// `'w` is Wickham's; she will not outlive it in any sense the county will
/// recognise.
///
/// Giving the reference an owner is all that was ever required. Before
/// the express arrived, the same declaration with no lifetime would not
/// even have been admitted to the house:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
///
/// /// Mrs. Wickham. She lives exactly as long as her husband's name.
/// struct MrsWickham<'w> {
///     husband: &'w Person,
/// }
///
/// let wickham = cast::mr_wickham();
/// let lydia = MrsWickham { husband: &wickham };
/// assert_eq!(lydia.husband.name, "Mr. Wickham"); // How well it sounds!
/// ```
#[derive(Debug)]
pub struct Settlement<'w> {
    /// The husband, borrowed for the whole of the arrangement.
    pub husband: &'w Person,
    /// Her equal share of the five thousand pounds, in pounds.
    pub share: u32,
    /// Allowed during her father's life.
    pub allowance: Fortune,
}

impl Settlement<'_> {
    /// Whether any man in his senses would accept these terms unassisted.
    ///
    /// Mr. Bennet's analysis: if the terms are this small and the debts
    /// are nonetheless discharged, somebody has paid. The function does
    /// not say who. Neither, for three chapters, does anybody else.
    pub fn somebody_has_paid(&self, debts_discharged: bool) -> bool {
        debts_discharged
            && !self.allowance.is_large()
            && self.share < WHAT_WICKHAM_IS_A_FOOL_TO_TAKE_LESS_THAN
    }
}

/// The scene: an express from Gracechurch Street.
pub fn scene() {
    let mut wickham = cast::mr_wickham();
    let mut lydia = cast::lydia_bennet();
    let nerves = Nerves::new();

    let express = Letter::new(
        "Mr. Gardiner",
        "Mr. Bennet",
        "They are not married, nor can I find there was any intention of being so.",
    );
    // Read aloud: once by Elizabeth, once by Jane to their mother.
    assert_eq!(express.read(), express.read());

    // A fortnight in the lowest state that nerves can be brought to...
    for _ in 0..14 {
        nerves.mention();
    }
    let despair = nerves.flutters();
    // ...reversed by nothing more than a shared reference to good news.
    let tidings = &express;
    assert!(tidings.read().contains("married"));
    nerves.mention();
    assert!(nerves.flutters() > despair, "she could hardly contain herself");

    let settlement = Settlement { husband: &wickham, share: 1_000, allowance: ALLOWANCE };
    assert!(settlement.somebody_has_paid(true), "it was not done with a patch of three lines");
    assert!(ALLOWANCE_AFTER < ALLOWANCE);

    // Haggerston has our directions.
    let engagement = propose(&mut wickham, &mut lydia, Answer::Yes)
        .expect("he has consented; nobody is quite sure why");
    let marriage = marry(engagement);
    assert_eq!(marriage.parties, ("Mr. Wickham", "Lydia Bennet"));
    assert_eq!(lydia.heart().attached_to(), Some("Mr. Wickham"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_man_in_his_senses_would_take_a_hundred_a_year() {
        assert!(!ALLOWANCE.is_large());
    }

    #[test]
    fn the_world_forgives_anything_that_compiles() {
        let wickham = cast::mr_wickham();
        let s = Settlement { husband: &wickham, share: 1_000, allowance: ALLOWANCE };
        assert_eq!(s.husband.name, "Mr. Wickham");
    }

    #[test]
    fn nerves_reverse_without_being_touched() {
        let nerves = Nerves::new();
        let everybody = [&nerves, &nerves, &nerves];
        for n in everybody {
            n.mention();
        }
        assert_eq!(nerves.flutters(), 3);
    }
}
