//! # Chapter 54: Pending Review
//!
//! Ports the Tuesday dinner at Longbourn.
//!
//! Two changes are in flight. Mr. Bingley's has been resubmitted after a
//! long absence and is awaiting approval from Mr. Darcy, whom he regards
//! with half-laughing alarm; the approval is in fact already given, but
//! has not been communicated to the author. Mr. Darcy's own change was
//! closed in Volume II and has not been reopened. Calls to Mr. Darcy
//! during this chapter neither return a value nor fail; they block. This
//! is a known issue and is expected to resolve itself in Chapter 58.

use crate::regency::prelude::*;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

/// Chapter 54.
pub const CHAPTER: Chapter = Chapter {
    number: 54,
    volume: Volume::III,
    title: "Pending Review",
    text: include_str!("../../book/chapter_54.md"),
    scene,
};

/// How long Pemberley takes to build, in seconds, as Mr. Darcy gave it to
/// Mrs. Bennet. He would not round it, though she gave him every
/// opportunity. (Rather more than four minutes; see chapter 6. Pemberley
/// does a great deal when it builds, and does all of it.)
pub const PEMBERLEY_BUILD_SECS: f64 = 247.207;

/// The warnings Mary's Clippy raised over the conversation at her end of
/// the table.
pub const MARYS_WARNINGS: u32 = 41;

/// The state of a change submitted for Mr. Darcy's approval.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Review {
    /// Submitted; the author is watching the reviewer's face.
    Pending,
    /// Approved, but nobody has told the author.
    ApprovedSilently,
    /// Closed. "A request, once closed, is never reopened by the man who made it."
    Closed,
}

/// Mrs. Bennet's reading of a benchmark: it is only worth repeating if it
/// can be rounded into something to boast of.
pub fn as_mrs_bennet_would_report(secs: f64) -> f64 {
    secs.round()
}

/// The scene: a large party at Longbourn.
///
/// Elizabeth waits all evening for Mr. Darcy to say something to her. He
/// is still in the room, so the channel is not closed; he simply sends
/// nothing:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// use std::sync::mpsc::{self, RecvTimeoutError};
/// use std::time::Duration;
///
/// let darcy = cast::mr_darcy();
/// let (_he_stood_by_her, elizabeth) = mpsc::channel::<&'static str>();
/// let evening = elizabeth.recv_timeout(Duration::from_millis(5));
/// assert_eq!(evening, Err(RecvTimeoutError::Timeout)); // "Teasing, teasing, man!"
/// assert!(!darcy.heart().is_engaged());
/// ```
pub fn scene() {
    let bingley = cast::mr_bingley();
    let darcy = cast::mr_darcy();
    let jane = cast::jane_bennet();
    let elizabeth = cast::elizabeth_bennet();
    let mrs_bennet = cast::mrs_bennet();
    let nerves = Nerves::new();

    let mut tuesday = Ball::at("Longbourn");
    for guest in [&bingley, &darcy, &jane, &elizabeth, &mrs_bennet] {
        tuesday.attend(guest);
    }
    assert_eq!(tuesday.attendees.len(), 5);
    assert!(tuesday.dances.is_empty(), "a dinner, not a ball; whist afterwards");

    // Jane happened to look round, and happened to smile: it was decided.
    let bingleys_change = Review::ApprovedSilently;
    let what_bingley_believes = Review::Pending;
    assert_ne!(bingleys_change, what_bingley_believes, "half-laughing alarm");

    // Darcy's own change, closed at Hunsford.
    let darcys_change = Review::Closed;
    assert_eq!(darcys_change, Review::Closed);

    // Ladies in so close a confederacy that there was not a single vacancy.
    let round_the_tea_table: [Option<&str>; 4] = [
        Some("Jane Bennet"),
        Some("Elizabeth Bennet"),
        Some("Kitty Bennet"),
        Some("one of the girls"),
    ];
    assert!(round_the_tea_table.iter().all(Option::is_some), "no chair for Mr. Darcy");

    // He stood by her for some minutes, in silence.
    let (he_stood_by_her, her_side) = mpsc::channel::<&'static str>();
    assert_eq!(her_side.recv_timeout(Duration::from_millis(1)), Err(RecvTimeoutError::Timeout));
    he_stood_by_her
        .send("Yes, she will remain there till Christmas.")
        .expect("she seized the opportunity");
    assert!(her_side.recv().expect("one remark").contains("Christmas"));
    drop(he_stood_by_her); // and, at last, he walked away
    assert_eq!(
        her_side.recv_timeout(Duration::from_millis(1)),
        Err(RecvTimeoutError::Disconnected)
    );

    // Partridges remarkably well done; the benchmark given to three places.
    assert!((as_mrs_bennet_would_report(PEMBERLEY_BUILD_SECS) - 247.0).abs() < f64::EPSILON);
    assert!(
        PEMBERLEY_BUILD_SECS.fract() > 0.0,
        "he would not round it, which she thought very proud"
    );
    const { assert!(MARYS_WARNINGS > 40, "Mary lints at compile time") };

    // In very great spirits.
    for _ in 0..MARYS_WARNINGS {
        nerves.mention();
    }
    assert!(nerves.flutters() >= MARYS_WARNINGS);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thing_decided_is_not_a_thing_done() {
        assert_ne!(Review::ApprovedSilently, Review::Closed);
        assert!(!cast::jane_bennet().heart().is_engaged());
    }

    #[test]
    fn darcy_gives_three_places_of_decimals() {
        let s = format!("{PEMBERLEY_BUILD_SECS:.3}");
        assert_eq!(s, "247.207");
    }

    #[test]
    fn jane_thinks_well_of_every_thread() {
        fn trusts<T: Send + Sync>(_: &T) {}
        trusts(&cast::jane_bennet());
        trusts(&cast::mr_bingley());
    }
}
