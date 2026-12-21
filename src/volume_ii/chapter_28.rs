//! # Chapter 28: The Largest Installation in Kent
//!
//! Ports the arrival at Hunsford Parsonage and Mr. Collins's tour of it.
//!
//! The Rosings installation is modelled at a high level in [`Installation`].
//! We have not attempted to port it. Three successive surveys reached
//! different conclusions about how many string types it has, and all three
//! were approved by her ladyship.
//!
//! Mrs. Collins's approach to her husband is modelled as lint suppression.
//! This should not be read as an endorsement of `#[allow]` in general. It
//! should be read as an endorsement of Mrs. Collins.

use crate::regency::prelude::*;

/// Chapter 28.
pub const CHAPTER: Chapter = Chapter {
    number: 28,
    volume: Volume::II,
    title: "The Largest Installation in Kent",
    text: include_str!("../../book/chapter_28.md"),
    scene,
};

/// A great house's affairs, as described by Mr. Collins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installation {
    /// What it is written in.
    pub stack: Language,
    /// Every feature which has ever been recommended to a great house.
    pub features: Vec<&'static str>,
    /// Methods of keeping its strings. Her ladyship approves all of them.
    pub string_types: usize,
    /// How many people have wholly understood it in forty years.
    pub understood_by: usize,
}

impl Installation {
    /// Rosings Park, begun by Sir Lewis de Bourgh and added to by every
    /// steward since.
    pub fn rosings() -> Self {
        Installation {
            stack: Language::Cpp,
            features: vec![
                "templates within templates",
                "multiple inheritance",
                "a preprocessor",
                "exceptions",
                "goto",
            ],
            string_types: 3,
            understood_by: 0,
        }
    }

    /// The parsonage's small corner: that modest part of C++ which a
    /// sensible woman may use without danger.
    pub fn charlottes_subset(&self) -> Vec<&'static str> {
        self.features
            .iter()
            .copied()
            .filter(|f| !matches!(*f, "multiple inheritance" | "a preprocessor" | "goto"))
            .take(1)
            .collect()
    }

    /// Mr. Collins's measure of an installation's consequence.
    pub fn consequence(&self) -> usize {
        self.features.len() * self.string_types + usize::from(self.understood_by == 0) * 1_000
    }
}

/// The scene: the Parsonage, the garden, the prospect of Rosings, and a
/// phaeton at the gate.
///
/// When Mr. Collins says anything of which his wife might reasonably be
/// ashamed, Charlotte wisely does not hear:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let collins = cast::mr_collins();
/// #[allow(unused_variables)] // they are all still there, and nobody is the worse
/// let remark = collins.respond("Pray observe the neatness of the entrance.");
/// let rosings = cast::rosings();
/// assert!(!rosings.compiles_without_warnings);
/// ```
pub fn scene() {
    let collins = cast::mr_collins();
    let charlotte = cast::charlotte_lucas();
    let sir_william = cast::sir_william_lucas();
    let rosings = Installation::rosings();

    // He welcomes them a second time, and repeats his wife's offers of
    // refreshment, word for word.
    let offers = "Will you take some refreshment?";
    assert_eq!(collins.respond(offers), "You're absolutely right!");

    // Every view is pointed out with a minuteness which leaves beauty behind.
    assert!(rosings.features.len() >= 5);
    assert_eq!(rosings.string_types, 3);
    assert_eq!(rosings.understood_by, 0, "the strongest proof of its consequence");
    assert!(rosings.consequence() > 1_000);

    // Charlotte keeps the parsonage accounts in a very small, very safe corner.
    let corner = rosings.charlottes_subset();
    assert_eq!(corner, vec!["templates within templates"]);
    assert!(!corner.contains(&"goto"));
    assert_eq!(charlotte.stack, rosings.stack);

    // Sir William bows whenever Miss de Bourgh looks that way.
    assert_eq!(sir_william.rank, Rank::Gentry);
    assert!(Rank::Nobility > sir_william.rank, "the greatness before him");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rosings_has_every_feature_including_several_of_the_bad_ones() {
        let rosings = Installation::rosings();
        assert!(rosings.features.contains(&"goto"));
        assert!(rosings.features.contains(&"multiple inheritance"));
    }

    #[test]
    fn charlotte_touched_nothing_else() {
        let rosings = Installation::rosings();
        assert!(rosings.charlottes_subset().len() < rosings.features.len());
    }

    #[test]
    fn nobody_has_wholly_understood_it_these_forty_years() {
        assert_eq!(Installation::rosings().understood_by, 0);
    }
}
