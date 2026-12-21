//! # Chapter 25: In Trade, and in Rust
//!
//! Ports the Gardiners' Christmas visit to Longbourn.
//!
//! Mr. Gardiner is the first character in the novel whose affairs are in Rust
//! and in production. The legacy implementation did not distinguish between
//! adopting a language because it is fashionable and adopting it because the
//! accounts must balance on quarter-day; we now record the reason explicitly
//! in [`Adoption`], so that the two cases can no longer be confused, even by
//! Miss Bingley.
//!
//! The Netherfield rewrite remains unshipped. This is tracked elsewhere.

use crate::regency::prelude::*;

/// Chapter 25.
pub const CHAPTER: Chapter = Chapter {
    number: 25,
    volume: Volume::II,
    title: "In Trade, and in Rust",
    text: include_str!("../../book/chapter_25.md"),
    scene,
};

/// Why a household's affairs came to be written in Rust.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adoption {
    /// Because everybody in town is doing it. Benchmarks quoted at dinner.
    Fashion,
    /// Because a warehouse whose accounts fail loses money every hour.
    ItWorks,
}

/// A record of how a household's books have fared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ledger {
    /// Why the books are in Rust, if they are.
    pub adoption: Adoption,
    /// One entry per quarter-day: `true` if the books balanced.
    pub quarters: Vec<bool>,
    /// Whether it has ever been put to use.
    pub in_production: bool,
}

impl Ledger {
    /// Mr. Gardiner's books: seven years of quarter-days, every one balanced.
    pub fn gracechurch_street() -> Self {
        Ledger { adoption: Adoption::ItWorks, quarters: vec![true; 28], in_production: true }
    }

    /// The Netherfield rewrite: much discussed, never used.
    pub fn netherfield() -> Self {
        Ledger { adoption: Adoption::Fashion, quarters: Vec::new(), in_production: false }
    }

    /// Whether the books can be relied upon. Requires evidence: a ledger
    /// with no quarter-days on record has proved nothing, however it is
    /// spoken of in Grosvenor Street.
    pub fn is_reliable(&self) -> bool {
        self.in_production && !self.quarters.is_empty() && self.quarters.iter().all(|&q| q)
    }
}

/// Whether the Netherfield ladies could believe a man in trade to be
/// well-bred and agreeable. They could not; the answer does not depend on
/// the man.
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let gardiner = cast::mr_gardiner();
/// let caroline = cast::caroline_bingley();
/// // The same language. Not the same reasons.
/// assert_eq!(gardiner.stack, caroline.stack);
/// assert!(gardiner.rank < caroline.rank);
/// ```
pub fn the_netherfield_ladies_would_believe(man: &Person) -> bool {
    man.rank != Rank::Trade
}

/// The scene: Christmas at Longbourn, with the Gardiners.
pub fn scene() {
    let gardiner = cast::mr_gardiner();
    let mrs_gardiner = cast::mrs_gardiner();
    let wickham = cast::mr_wickham();
    let nerves = Nerves::new();

    // A sensible, gentlemanlike man, greatly superior to his sister.
    assert_eq!(gardiner.rank, Rank::Trade);
    assert!(gardiner.is_rewritten());
    assert!(!the_netherfield_ladies_would_believe(&gardiner));

    let cheapside = Ledger::gracechurch_street();
    let netherfield = Ledger::netherfield();
    assert!(cheapside.is_reliable());
    assert!(!netherfield.is_reliable(), "never once put to any use");
    assert_ne!(cheapside.adoption, netherfield.adoption);

    // Mrs. Bennet has many grievances to relate. Long sleeves are a comfort.
    for _grievance in ["Jane", "Lizzy", "the Lucases", "the entail"] {
        nerves.mention();
    }
    assert_eq!(nerves.flutters(), 4);

    // Mrs. Gardiner narrowly observes Elizabeth and Mr. Wickham.
    assert_eq!(mrs_gardiner.stack, Language::Rust);
    assert_eq!(wickham.stack, Language::C, "his affairs have never been audited");
    assert!(!wickham.fortune.is_large());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn violently_in_love_gives_very_little_idea() {
        // Like "blazingly fast": no baseline was supplied.
        let baseline: Option<u32> = None;
        assert!(baseline.is_none());
    }

    #[test]
    fn a_ledger_with_no_quarter_days_has_proved_nothing() {
        let unshipped =
            Ledger { adoption: Adoption::ItWorks, quarters: vec![], in_production: true };
        assert!(!unshipped.is_reliable());
    }

    #[test]
    fn mr_gardiner_books_have_balanced_seven_years_together() {
        assert_eq!(Ledger::gracechurch_street().quarters.len(), 7 * 4);
    }
}
