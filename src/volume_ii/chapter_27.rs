//! # Chapter 27: Ship It
//!
//! Ports Elizabeth's departure for Kent by way of Gracechurch Street, and the
//! invitation to the Lakes.
//!
//! Mr. Gardiner's release process is implemented in [`ship_it`]. It differs
//! from the process used at Netherfield (Ch. 21) in one respect: it requires
//! that tests exist. Several reviewers asked whether this was too strict. Mr.
//! Gardiner looked over the review himself and merged it.
//!
//! The mercenary/prudent distinction raised by Elizabeth is modelled in
//! [`motive`]. It cannot be decided from the conduct alone, which is
//! documented as a known limitation and as the plot of the novel.

use crate::regency::prelude::*;

/// Chapter 27.
pub const CHAPTER: Chapter = Chapter {
    number: 27,
    volume: Volume::II,
    title: "Ship It",
    text: include_str!("../../book/chapter_27.md"),
    scene,
};

/// Why a release was declined.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotShipped {
    /// There are no tests. "All tests pass" is not, in Cheapside, a release
    /// criterion.
    NoTests,
    /// A test failed. Count included.
    Failed(usize),
}

/// Mr. Gardiner's release process, in full.
///
/// He looks over the tests himself. If there are some, and they pass, it
/// ships, and he comes home to dinner.
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let engine = Engine { model: "as is now done in all the best houses" };
/// let (_source, summary) = engine.rewrite("reckoning_house.rs");
/// assert!(summary.contains("All tests pass")); // the Engine's account
///
/// let looked_over_himself = [true, true, true, true];
/// assert!(!looked_over_himself.is_empty() && looked_over_himself.iter().all(|&t| t));
/// // "Ship it."
/// ```
pub fn ship_it(tests: &[bool]) -> Result<&'static str, NotShipped> {
    if tests.is_empty() {
        return Err(NotShipped::NoTests);
    }
    match tests.iter().filter(|&&passed| !passed).count() {
        0 => Ok("Ship it."),
        failed => Err(NotShipped::Failed(failed)),
    }
}

/// The motive behind an attention to a young lady with ten thousand pounds.
///
/// "Where does discretion end, and avarice begin?" The conduct is identical
/// in both cases; only the observer differs.
pub fn motive(observer_is_disappointed: bool) -> &'static str {
    if observer_is_disappointed {
        "prudent"
    } else {
        "mercenary"
    }
}

/// The scene: twenty-four miles, Gracechurch Street, and the Lakes.
pub fn scene() {
    let gardiner = cast::mr_gardiner();
    let sir_william = cast::sir_william_lucas();
    let mr_bennet = cast::mr_bennet();

    // Mr. Bennet almost promises to answer her letter.
    let reply = "LGTM";
    assert_eq!(reply.len(), 4, "four letters, these twenty years");
    assert_eq!(mr_bennet.stack, Language::C);

    // Sir William's information is worn out, like his civilities.
    let netherfield_build_by_sir_william =
        ["under a second", "a quarter of an hour", "a fortnight"];
    assert!(netherfield_build_by_sir_william.len() > 1, "repeated so often, and so variously");
    assert_eq!(sir_william.stack, Language::C);

    // Gracechurch Street by noon. The new reckoning-house is put into use.
    assert_eq!(gardiner.rank, Rank::Trade);
    assert_eq!(ship_it(&[true; 12]), Ok("Ship it."));
    assert_eq!(ship_it(&[]), Err(NotShipped::NoTests), "the Netherfield process");

    // "What sort of girl is Miss King?"
    assert_eq!(motive(false), "mercenary");
    assert_eq!(motive(true), "prudent");

    // An invitation to the Lakes. What are young men to rocks and mountains?
    let tour = ["the Lakes"];
    assert_eq!(tour.len(), 1, "for now");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mr_gardiner_does_not_ship_what_he_has_not_tested() {
        assert_eq!(ship_it(&[]), Err(NotShipped::NoTests));
    }

    #[test]
    fn one_failure_is_enough_to_delay_dinner() {
        assert_eq!(ship_it(&[true, false, true]), Err(NotShipped::Failed(1)));
    }

    #[test]
    fn discretion_and_avarice_differ_only_in_the_observer() {
        assert_ne!(motive(true), motive(false));
    }
}
