//! # Chapter 5: A Right to Be Proud
//!
//! Ports the morning call of the Lucases, and Mary's remarks upon pride.
//!
//! Two behaviours are preserved from the legacy implementation. First, Sir
//! William's benchmark, which is quoted on every visit and never twice alike;
//! we model the quotation as a lossy transformation ([`Benchmark::as_repeated_by_sir_william`])
//! rather than attempt to correct it, since correcting Sir William was not in
//! scope for this chapter or, it is believed, for any other. Second, Miss
//! Lucas's accounts, which are in C++ and stay in C++. She has not asked for a
//! migration and declines to be offered one.
//!
//! Mary's distinction between pride and vanity was raised in review as a lint.
//! It has been accepted.

use crate::regency::prelude::*;

/// Chapter 5.
///
/// Pride and prejudice are both shared borrows, and may therefore be held
/// against the same gentleman at the same time, by any number of people:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let darcy = cast::mr_darcy();
/// let his = Pride::of(&darcy);
/// let hers = Prejudice::form(&darcy, "he had mortified _mine_");
/// let mrs_bennets = Prejudice::form(&darcy, "he would not talk to Mrs. Long");
/// assert!(his.still_held() && hers.still_held() && mrs_bennets.still_held());
/// ```
pub const CHAPTER: Chapter = Chapter {
    number: 5,
    volume: Volume::I,
    title: "A Right to Be Proud",
    text: include_str!("../../book/chapter_05.md"),
    scene,
};

/// A benchmark, as taken by one of the gentlemen of the household.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Benchmark {
    /// What was measured.
    pub of: &'static str,
    /// How long it took, in nanoseconds.
    pub nanos: u64,
}

impl Benchmark {
    /// The benchmark as Sir William repeats it at the next house he calls at.
    ///
    /// He remembers the number and forgets the unit, which he supplies
    /// afresh each time from whatever sounds most distinguished.
    pub fn as_repeated_by_sir_william(self, calls_paid: u64) -> Benchmark {
        Benchmark {
            of: "the presentation at St. James's",
            nanos: self.nanos * 1_000u64.pow((calls_paid % 3) as u32),
        }
    }
}

/// Mary's distinction, as she would have it entered in the documentation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failing {
    /// Relates to our opinion of ourselves. Compare: the compiler's opinion
    /// of a program.
    Pride,
    /// Relates to what we would have others think of us. Compare: a benchmark.
    Vanity,
}

/// Classify a failing. Mary has done this for every acquaintance she has.
pub fn classify(concerns_ones_own_opinion: bool) -> Failing {
    if concerns_ones_own_opinion {
        Failing::Pride
    } else {
        Failing::Vanity
    }
}

/// The scene: the morning after the assembly, at Longbourn.
pub fn scene() {
    let darcy = cast::mr_darcy();
    let charlotte = cast::charlotte_lucas();
    let sir_william = cast::sir_william_lucas();
    let nerves = Nerves::new();

    // Taken in the very presence-chamber.
    let original = Benchmark { of: "the levee", nanos: 42 };
    let quotations: Vec<Benchmark> =
        (0..3).map(|n| original.as_repeated_by_sir_william(n)).collect();
    assert!(quotations.iter().all(|q| q.of != original.of), "never since understood");
    assert_ne!(quotations[1], quotations[2], "never twice alike");
    assert_eq!(sir_william.stack, Language::C);

    // Miss Lucas's accounts are in C++, and they answer.
    assert_eq!(charlotte.stack, Language::Cpp);
    assert!(!charlotte.is_rewritten());

    // He has a _right_ to be proud. Two shared borrows of the same gentleman.
    let his_pride = Pride::of(&darcy);
    let her_prejudice =
        Prejudice::form(&darcy, "to be only just tolerable, and not even memory-safe");
    assert!(std::ptr::eq(his_pride.of, her_prejudice.against));

    // "I believe, ma'am, I may safely promise you _never_ to dance with him."
    assert!(her_prejudice.still_held());

    // Mary has read the whole of the book upon the borrow checker, twice.
    assert_eq!(classify(true), Failing::Pride);
    assert_eq!(classify(false), Failing::Vanity);

    // Mrs. Long, who does not keep a carriage, is mentioned.
    nerves.mention();
    assert!(nerves.flutters() >= 1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sir_william_never_quotes_a_benchmark_twice_alike() {
        let b = Benchmark { of: "the levee", nanos: 7 };
        assert_ne!(b.as_repeated_by_sir_william(1), b.as_repeated_by_sir_william(2));
    }

    #[test]
    fn a_person_may_be_proud_without_being_vain() {
        assert_ne!(classify(true), classify(false));
    }

    #[test]
    fn charlotte_has_not_asked_for_a_migration() {
        let charlotte = cast::charlotte_lucas();
        assert_eq!(charlotte.stack, Language::Cpp);
    }
}
