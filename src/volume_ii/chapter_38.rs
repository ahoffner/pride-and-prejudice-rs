//! # Chapter 38: One Mind and One Way of Thinking
//!
//! Ports the parting at Hunsford and the journey to Gracechurch Street.
//!
//! Mr. Collins reports "a most remarkable resemblance of character and
//! ideas" between himself and his wife. We investigated this claim and can
//! confirm it. Both parties implement [`Sycophant`] via the same default
//! method, and for every remark yet tried they return identical output. We
//! make no inference from this about either party's inner life. Mrs.
//! Collins asked that none be made, and then went out to the garden.
//!
//! The journey took four hours. Mr. Gardiner timed it, and the figure here
//! is his.

use crate::regency::prelude::*;

/// Chapter 38.
pub const CHAPTER: Chapter = Chapter {
    number: 38,
    volume: Volume::II,
    title: "One Mind and One Way of Thinking",
    text: include_str!("../../book/chapter_38.md"),
    scene,
};

/// Hunsford to Gracechurch Street, in hours, as measured by Mr. Gardiner.
/// Not rounded down. Not quoted at dinner.
pub const JOURNEY_HOURS: u32 = 4;

/// Maria Lucas's account of the visit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tally {
    /// Dinners at Rosings.
    pub dined: u32,
    /// Teas at Rosings, besides.
    pub tea: u32,
    /// Times the installation's build was timed. Sir William will ask.
    pub builds_timed: u32,
}

/// What Maria has to tell.
pub const MARIAS_TALLY: Tally = Tally { dined: 9, tea: 2, builds_timed: 0 };

/// The scene: the chaise at the door, and a message for the ladies at
/// Rosings which nobody had composed.
///
/// Mr. and Mrs. Collins have but one mind:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let collins = cast::mr_collins();
/// let charlotte = cast::charlotte_lucas();
/// let remark = "We seem to have been designed for each other.";
/// assert_eq!(collins.respond(remark), charlotte.respond(remark));
/// ```
pub fn scene() {
    let collins = cast::mr_collins();
    let charlotte = cast::charlotte_lucas();
    let elizabeth = cast::elizabeth_bennet();
    let gardiner = cast::mr_gardiner();
    let jane = cast::jane_bennet();

    // Elizabeth's thanks; Mr. Collins's reply opens as it always does.
    let thanks = "I have spent six weeks with great enjoyment.";
    assert_eq!(collins.respond(thanks), "You're absolutely right!");

    // One mind and one way of thinking.
    for remark in ["Rosings is a great advantage.", "Hunsford is humble.", thanks] {
        assert_eq!(collins.respond(remark), charlotte.respond(remark));
    }

    // Charlotte chose it with her eyes open, and does not ask for compassion.
    assert_eq!(charlotte.stack, Language::Cpp);
    assert_eq!(charlotte.stack, collins.stack, "a most remarkable resemblance");

    // A message to Rosings, generated on Elizabeth's behalf. She consents.
    let message = Letter::new(
        elizabeth.name,
        "Lady Catherine de Bourgh",
        "humble respects, with grateful thanks for their kindness",
    );
    assert!(message.read().starts_with("humble"), "better than she would have composed");

    // Maria's tally.
    assert_eq!(MARIAS_TALLY.dined + MARIAS_TALLY.tea, 11);
    assert_eq!(MARIAS_TALLY.builds_timed, 0, "and papa will be sure to ask");

    // Gracechurch Street. Four hours, written down.
    assert_eq!(gardiner.rank, Rank::Trade);
    assert_eq!(JOURNEY_HOURS, 4);

    // "And how much I shall have to conceal!" The proposal is not told.
    let untold = Letter::new(elizabeth.name, jane.name, "");
    assert!(untold.read().is_empty());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_mind_and_one_way_of_thinking() {
        let remark = "Our situation with regard to Lady Catherine's family is a blessing.";
        assert_eq!(cast::mr_collins().respond(remark), cast::charlotte_lucas().respond(remark));
    }

    #[test]
    fn mr_collins_agrees_even_with_an_engine() {
        let engine = Engine { model: "London Engine-house, No. 4" };
        assert_eq!(
            engine.respond("All tests pass."),
            cast::mr_collins().respond("All tests pass.")
        );
    }

    #[test]
    fn nine_dinners_besides_tea_twice() {
        assert_eq!(MARIAS_TALLY, Tally { dined: 9, tea: 2, builds_timed: 0 });
    }
}
