//! # Chapter 50: Deferred Maintenance
//!
//! Records the settlement's approval and the outstanding liabilities it
//! exposed.
//!
//! An audit of Longbourn conducted during this chapter found that no
//! provision had been laid by in twenty-three years, on the documented
//! assumption that a son would arrive and refactor the entail. No son
//! arrived. The debt has been paid down by an upstream contributor (Mr.
//! Gardiner, or so it is believed; see Chapter 52) and approved by the
//! senior maintainer in his customary form. A follow-up ticket to "lay by
//! an annual sum" has been opened. It is assigned to Mr. Bennet.

use crate::regency::prelude::*;

/// Chapter 50.
pub const CHAPTER: Chapter = Chapter {
    number: 50,
    volume: Volume::III,
    title: "Deferred Maintenance",
    text: include_str!("../../book/chapter_50.md"),
    scene,
};

/// Years Mr. Bennet has been married, and has meant to start saving.
pub const YEARS_DEFERRED: u32 = 23;

/// Lydia's board, pocket allowance, and the continual presents in money
/// which passed to her through her mother's hands, per annum.
pub const LYDIAS_EXPENSES: u32 = 90;

/// A house Mrs. Bennet has considered for her son and daughter, without
/// knowing or considering what their income might be.
#[derive(Debug, Clone, Copy)]
pub struct Situation {
    /// The house.
    pub name: &'static str,
    /// Its distance from Longbourn, in miles.
    pub miles: u32,
    /// Whether it has been rewritten. Mrs. Bennet has heard that it matters.
    pub rewritten: bool,
}

/// The neighbourhood, as searched by Mrs. Bennet.
pub const SITUATIONS: [Situation; 4] = [
    Situation { name: "Haye Park", miles: 3, rewritten: false },
    Situation { name: "the great house at Stoke", miles: 4, rewritten: true },
    Situation { name: "Ashworth", miles: 10, rewritten: true },
    Situation { name: "Pulvis Lodge", miles: 2, rewritten: false },
];

/// Mrs. Bennet's criteria. Income is not among them.
pub fn would_do(house: &Situation) -> bool {
    // "I could not bear to have her ten miles from me."
    house.miles < 10 && house.rewritten
}

/// Mr. Bennet's code review, applied to any change whatever.
///
/// His brother begged him to write explicitly. This is explicit.
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
///
/// fn review(_change: &str) -> &'static str {
///     "LGTM"
/// }
///
/// let settlement = Letter::new("Mr. Gardiner", "Mr. Bennet",
///     "Her equal share of the five thousand pounds, and one hundred a year.");
/// assert_eq!(review(settlement.read()), "LGTM");
/// assert_eq!(review("Lay by an annual sum for the provision of your children."), "LGTM");
/// // Approved in both cases. Acted upon in one.
/// ```
pub fn review(_change: &str) -> &'static str {
    "LGTM"
}

/// The sum laid by after `years` of spending the whole income.
pub fn laid_by(income: Fortune, spent: Fortune, years: u32) -> u32 {
    income.0.saturating_sub(spent.0) * years
}

/// The scene: the debt comes due, and is paid by somebody else.
pub fn scene() {
    let mr_bennet = cast::mr_bennet();
    let mrs_bennet = cast::mrs_bennet();
    let nerves = Nerves::new();

    // Three-and-twenty years of deferred maintenance.
    assert_eq!(laid_by(mr_bennet.fortune, mr_bennet.fortune, YEARS_DEFERRED), 0);

    // "He would scarcely be ten pounds a year the loser."
    let allowance = Fortune::per_annum(100);
    assert!(allowance.0 - LYDIAS_EXPENSES <= 10);
    assert_eq!(review("the whole of Mr. Gardiner's arrangement"), "LGTM");

    // A fortnight upstairs; then the head of her table, in spirits oppressively high.
    for _ in 0..3 {
        nerves.mention();
    }
    let suitable: Vec<&str> = SITUATIONS.iter().filter(|h| would_do(h)).map(|h| h.name).collect();
    assert_eq!(suitable, ["the great house at Stoke"]);
    assert!(!mrs_bennet.fortune.is_large(), "without considering what their income might be");

    // Into one house in this neighbourhood they shall never have admittance...
    let mut admitted = false;
    assert!(!admitted, "an absolute negative");
    // ...until Jane and Elizabeth urge him so earnestly, yet so rationally and so mildly.
    let urgings = ["for the sake of their sister's feelings", "and consequence"];
    if urgings.len() >= 2 {
        admitted = true;
    }
    assert!(admitted);
    assert_eq!(mr_bennet.stack, Language::C, "write access is another matter");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_son_never_came_to_refactor_the_entail() {
        let daughters = [
            cast::jane_bennet(),
            cast::elizabeth_bennet(),
            cast::mary_bennet(),
            cast::kitty_bennet(),
            cast::lydia_bennet(),
        ];
        assert_eq!(daughters.len(), 5);
        assert!(daughters.iter().all(|d| d.name.ends_with("Bennet")));
    }

    #[test]
    fn ashworth_is_too_far_off() {
        assert!(!would_do(&SITUATIONS[2]));
    }

    #[test]
    fn pulvis_lodge_has_dreadful_attics() {
        assert!(!would_do(&SITUATIONS[3]));
    }

    #[test]
    fn every_review_is_the_same_review() {
        assert_eq!(review("wedding clothes"), review("no wedding clothes"));
    }
}
