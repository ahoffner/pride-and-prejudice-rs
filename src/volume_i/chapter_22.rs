//! # Chapter 22: Legacy Support
//!
//! Ports Miss Lucas's acceptance of Mr. Collins.
//!
//! The legacy implementation presented Charlotte's decision as a lapse of
//! judgement. On review we consider it a straightforward long-term-support
//! decision, and have modelled it as one: [`Establishment::is_preferable`]
//! weighs tenure, and does not take romance as a parameter, because Charlotte
//! never passed one.
//!
//! Mr. Collins's second proposal in three days reuses the first with the name
//! changed. This was flagged as duplicated code and closed as "works as
//! intended".

use crate::regency::prelude::*;

/// Chapter 22.
pub const CHAPTER: Chapter = Chapter {
    number: 22,
    volume: Volume::I,
    title: "Legacy Support",
    text: include_str!("../../book/chapter_22.md"),
    scene,
};

/// Mr. Collins's proposal, as delivered on Wednesday and again on Friday.
///
/// The recipient is the only parameter. Everything else is reused.
pub fn the_speech(to: &str) -> String {
    format!(
        "My dear {to}, my reasons for marrying are, first, that I think it a right thing \
         for every clergyman in easy circumstances; secondly, that it will add very greatly \
         to my happiness; and thirdly, that it is the particular advice of my patroness."
    )
}

/// What a sensible woman of twenty-seven considers in an offer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Establishment {
    /// What the household is written in.
    pub stack: Language,
    /// How many more years it can be expected to keep running.
    pub years_of_support: u32,
    /// Whether it is fashionable. Recorded for completeness; not weighed.
    pub fashionable: bool,
}

impl Establishment {
    /// Whether this establishment is preferable to another.
    ///
    /// Compares tenure only. Elegance and fashion are not parameters.
    pub fn is_preferable(&self, other: &Establishment) -> bool {
        self.years_of_support > other.years_of_support
    }
}

/// The parsonage at Hunsford, with Longbourn at the end of it.
pub const HUNSFORD: Establishment =
    Establishment { stack: Language::Cpp, years_of_support: 40, fashionable: false };

/// The condition of remaining at home, unprovided for.
pub const AN_OLD_MAID: Establishment =
    Establishment { stack: Language::C, years_of_support: 0, fashionable: false };

/// The scene: Charlotte accepts Mr. Collins.
///
/// She asks only a comfortable home. The type system asks nothing more:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let mut collins = cast::mr_collins();
/// let mut charlotte = cast::charlotte_lucas();
/// // "I am not romantic, you know; I never was."
/// let engagement = propose(&mut collins, &mut charlotte, Answer::Yes).unwrap();
/// let _hunsford = marry(engagement);
/// assert_eq!(charlotte.stack, Language::Cpp);
/// assert_eq!(charlotte.heart().attached_to(), Some("Mr. Collins"));
/// ```
pub fn scene() {
    let mut collins = cast::mr_collins();
    let mut charlotte = cast::charlotte_lucas();
    let elizabeth = cast::elizabeth_bennet();

    // The same speech as Wednesday, with the name changed.
    let wednesday = the_speech("Cousin Elizabeth");
    let friday = the_speech("Miss Lucas");
    assert_ne!(wednesday, friday);
    assert_eq!(wednesday.len() - "Cousin Elizabeth".len(), friday.len() - "Miss Lucas".len());

    // Charlotte weighs the offer. Romance is not consulted.
    assert!(HUNSFORD.is_preferable(&AN_OLD_MAID));
    const { assert!(!HUNSFORD.fashionable, "checked at compile time, like all her decisions") };
    assert_eq!(HUNSFORD.stack, charlotte.stack, "she was always going to maintain C++");

    // Everything is settled in as short a time as his long speeches allow.
    let engagement = propose(&mut collins, &mut charlotte, Answer::Yes)
        .expect("the lady felt no inclination to trifle with his happiness");
    assert_eq!(engagement.beloved, "Charlotte Lucas");
    let marriage = marry(engagement);
    assert_eq!(marriage.parties, ("Mr. Collins", "Charlotte Lucas"));

    // "Engaged to Mr. Collins! My dear Charlotte -- impossible!"
    assert!(charlotte.heart().is_engaged());
    assert!(!elizabeth.heart().is_engaged());
    assert_eq!(collins.respond("I am not romantic, you know."), "You're absolutely right!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_offers_of_marriage_within_three_days() {
        let mut collins = cast::mr_collins();
        let mut lizzy = cast::elizabeth_bennet();
        let mut charlotte = cast::charlotte_lucas();
        assert!(
            propose(&mut collins, &mut lizzy, Answer::No("You could not make me happy")).is_err()
        );
        let _ = marry(propose(&mut collins, &mut charlotte, Answer::Yes).unwrap());
    }

    #[test]
    fn security_of_tenure_is_not_the_newest_thing() {
        const {
            assert!(!HUNSFORD.fashionable);
            assert!(HUNSFORD.years_of_support >= 40);
        }
    }

    #[test]
    fn sir_william_was_right_about_one_benchmark() {
        // "Ten times as large." A statically linked rewrite is larger than
        // the C it replaced. It is the only figure he has ever quoted correctly.
        let c_binary_kib = 40_u32;
        let rust_binary_kib = 400_u32;
        assert!(rust_binary_kib >= 10 * c_binary_kib);
    }
}
