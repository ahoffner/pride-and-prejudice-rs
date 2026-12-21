//! # Chapter 43: Zero Warnings, Zero Unsafe
//!
//! Ports the visit to Pemberley.
//!
//! This is the first chapter in which a visitor compiles a Rust estate and
//! the estate is found to be as described. We had no prior art. The legacy
//! implementation conveyed the quality of the place entirely through
//! landscape and furniture; we have retained both and added a [`Survey`],
//! which counts what Elizabeth counted, and a [`Verdict`], which records the
//! difference between a fashion done well and the thing itself.
//!
//! Mrs. Reynolds's testimony has been formalised as [`Review`]. It was
//! reviewed by Mr. Darcy, who left four comments, all of them kind.

use crate::regency::prelude::*;

/// Chapter 43.
pub const CHAPTER: Chapter = Chapter {
    number: 43,
    volume: Volume::III,
    title: "Zero Warnings, Zero Unsafe",
    text: include_str!("../../book/chapter_43.md"),
    scene,
};

/// What Mr. Gardiner's build showed, upon his knee, on the drive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Survey {
    /// Warnings emitted. Longbourn's figure is not recorded here, out of
    /// respect for the family.
    pub warnings: u32,
    /// `unsafe` blocks, looked for as one looks for the damp.
    pub unsafe_blocks: u32,
    /// Public items with no documentation.
    pub undocumented_items: u32,
    /// Documentation examples that had been run, and passed.
    pub examples_passing: u32,
    /// Documentation examples in total.
    pub examples: u32,
    /// Benchmarks kept for the purpose of being mentioned at dinner.
    pub boastful_benchmarks: u32,
}

impl Survey {
    /// Survey an estate. Only Pemberley is known to survey this well.
    ///
    /// Pemberley is surveyed in the prelude itself, which is the highest
    /// compliment a prelude can pay:
    ///
    /// ```
    /// use pride_and_prejudice::regency::prelude::*;
    /// let pemberley = cast::pemberley();
    /// assert!(pemberley.compiles_without_warnings);
    /// assert!(!cast::netherfield().compiles_without_warnings);
    /// ```
    pub fn of(estate: &Estate) -> Self {
        if estate.compiles_without_warnings {
            Survey {
                warnings: 0,
                unsafe_blocks: 0,
                undocumented_items: 0,
                examples_passing: 1_811,
                examples: 1_811,
                boastful_benchmarks: 0,
            }
        } else {
            // Netherfield, as delivered by the Engines: "All tests pass."
            Survey {
                warnings: 212,
                unsafe_blocks: 3,
                undocumented_items: 640,
                examples_passing: 0,
                examples: 0,
                boastful_benchmarks: 14,
            }
        }
    }

    /// Whether natural beauty has been counteracted by an awkward taste.
    pub fn awkward_taste(&self) -> bool {
        self.warnings > 0
            || self.unsafe_blocks > 0
            || self.undocumented_items > 0
            || self.examples_passing < self.examples
    }
}

/// Elizabeth's judgement of a Rust estate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Praised in drawing-rooms by persons who could not tell a lifetime
    /// from a long engagement.
    TheFashion,
    /// Nothing blazingly fast that had no occasion to be.
    TheThingItself,
}

/// Judge an estate by substance. Boasting counts against it.
pub fn judge(survey: &Survey) -> Verdict {
    if survey.awkward_taste() || survey.boastful_benchmarks > 0 {
        Verdict::TheFashion
    } else {
        Verdict::TheThingItself
    }
}

/// A code review, as Mrs. Reynolds describes them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Review {
    /// What is wrong.
    pub what: &'static str,
    /// Why.
    pub why: &'static str,
    /// How it might be mended.
    pub how_to_mend: &'static str,
    /// Thanks for the trouble. Never omitted.
    pub thanks: bool,
    /// Cross words. Never observed since he was four years old.
    pub cross_words: u32,
}

/// Mr. Darcy reviews a patch from a person of no consequence. He reads
/// every line himself.
pub fn review(_patch: &str) -> Review {
    Review {
        what: "this does not compile",
        why: "the reference outlives the thing it refers to",
        how_to_mend: "take ownership, or shorten the borrow",
        thanks: true,
        cross_words: 0,
    }
}

/// The commit history of Pemberley: (author, reverted).
pub const HISTORY: [(&str, bool); 4] = [
    ("Mr. Darcy (the late)", false),
    ("Mr. Wickham", true), // framed, over the mantelpiece
    ("Mr. Darcy", false),
    ("Georgiana Darcy", false),
];

/// "And of this place I might have been mistress!"
///
/// There is only one Pemberley, and she may not have a copy of it to be
/// mistress of instead:
///
/// ```compile_fail,E0599
/// use pride_and_prejudice::regency::prelude::*;
/// let pemberley = cast::pemberley();
/// let hers = pemberley.clone(); // error[E0599]: no method named `clone`
/// ```
pub fn might_be_something(survey: &Survey) -> bool {
    judge(survey) == Verdict::TheThingItself
}

/// The scene: Pemberley, the housekeeper, the miniatures, and the owner of
/// it himself.
pub fn scene() {
    let pemberley = cast::pemberley();
    let darcy = cast::mr_darcy();
    let elizabeth = cast::elizabeth_bennet();
    let mr_gardiner = cast::mr_gardiner();

    // The lodge-keeper sees no objection to a stranger building the place.
    let survey = Survey::of(&pemberley);
    assert!(!survey.awkward_taste());
    assert_eq!(judge(&survey), Verdict::TheThingItself);
    assert!(might_be_something(&survey));

    // Netherfield, for comparison. Elizabeth does not say this aloud.
    let netherfield = Survey::of(&cast::netherfield());
    assert_eq!(judge(&netherfield), Verdict::TheFashion);

    // The miniatures. Exactly one commit was ever reverted, and we know whose.
    let reverted: Vec<_> = HISTORY.iter().filter(|(_, r)| *r).map(|(a, _)| *a).collect();
    assert_eq!(reverted, ["Mr. Wickham"]);

    // Mrs. Reynolds's testimony.
    let r = review("a first patch, from the stable-boy's son");
    assert_eq!(r.cross_words, 0);
    assert!(r.thanks);

    // The prejudice is not yet overcome; that is a later chapter. But it is
    // held, now, against a man who is plainly not what it says.
    let prejudice = Prejudice::form(&darcy, "he is not a good-tempered man");
    assert!(prejudice.still_held());
    assert_ne!(prejudice.grounds, "the testimony of an intelligent servant");

    // Mr. Gardiner is in Rust because his invoices ceased to go astray.
    assert_eq!(mr_gardiner.stack, Language::Rust);
    assert_eq!(mr_gardiner.rank, Rank::Trade);
    assert!(darcy.rank > mr_gardiner.rank, "he sustained it with fortitude");

    // She is not mistress of it.
    assert!(!elizabeth.heart().is_engaged());
    assert_eq!(pemberley.county, "Derbyshire");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mrs_reynolds_never_knew_a_cross_word_from_him() {
        assert_eq!(review("anything at all").cross_words, 0);
    }

    #[test]
    fn the_examples_had_been_run_and_passed() {
        let s = Survey::of(&cast::pemberley());
        assert!(s.examples > 0);
        assert_eq!(s.examples_passing, s.examples);
    }

    #[test]
    fn it_was_not_the_fashion_that_had_been_done_well() {
        let mut fashionable = Survey::of(&cast::pemberley());
        fashionable.boastful_benchmarks = 1;
        assert_eq!(judge(&fashionable), Verdict::TheFashion);
    }

    #[test]
    fn only_one_commit_in_the_history_of_pemberley_was_ever_reverted() {
        assert_eq!(HISTORY.iter().filter(|(_, r)| *r).count(), 1);
    }
}
