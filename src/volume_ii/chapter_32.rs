//! # Chapter 32: Fifty Miles of Good Road
//!
//! Ports Mr. Darcy's first unaccompanied call at the Parsonage.
//!
//! The legacy implementation left the question of whether fifty miles is
//! "a very easy distance" to be settled by conversation, and both parties
//! were right on their own hardware. We have made nearness a function of
//! fortune, per the lady's submission ("where there is fortune to make the
//! expenses of travelling unimportant, distance becomes no evil"). The
//! gentleman approved the implementation without once agreeing with her.
//!
//! No proposal is made in this chapter. Reviewers who expected one are
//! referred to Chapter 34, and are asked not to draw their chairs closer
//! in the meantime.

use crate::regency::prelude::*;

/// Chapter 32.
pub const CHAPTER: Chapter = Chapter {
    number: 32,
    volume: Volume::II,
    title: "Fifty Miles of Good Road",
    text: include_str!("../../book/chapter_32.md"),
    scene,
};

/// Hunsford to Longbourn, in miles. "Nearly fifty."
pub const HUNSFORD_TO_LONGBOURN: u32 = 50;

/// Whether a lady settled `miles` from her family, on the given income, is
/// settled _near_ them.
///
/// The far and the near must be relative, like every benchmark ever quoted
/// at a dinner. Where there is a large fortune, distance is only latency,
/// and latency on a good road is of very little consequence. Where there is
/// not, Elizabeth will not call it near under _half_ the present distance.
///
/// The same measurement, taken on two machines:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let darcy = cast::mr_darcy();
/// let collins = cast::mr_collins();
/// // "What is fifty miles of good road?"
/// assert!(darcy.fortune.is_large());
/// // "Not such a one as will allow of frequent journeys."
/// assert!(!collins.fortune.is_large());
/// ```
pub fn is_near(miles: u32, income: Fortune) -> bool {
    income.is_large() || miles < HUNSFORD_TO_LONGBOURN / 2
}

/// Charlotte's hypothesis, tested against the only telemetry available.
///
/// Returns `true` if the evidence supports his being in love. It never quite
/// does: a steadfast gaze with nothing said is consistent with admiration,
/// with absence of mind, and with reading a long diff.
pub fn charlotte_is_sure(words_spoken: u32, minutes_gazing: u32) -> bool {
    words_spoken > minutes_gazing
}

/// The scene: a ring at the door, and Mr. Darcy only.
pub fn scene() {
    let elizabeth = cast::elizabeth_bennet();
    let darcy = cast::mr_darcy();
    let fitzwilliam = cast::colonel_fitzwilliam();
    let netherfield = cast::netherfield();

    // A half-finished letter, put away from her ladyship's review.
    let to_jane = Letter::new(elizabeth.name, "Jane Bennet", "My dearest Jane, ");
    assert!(to_jane.read().ends_with(' '), "half-finished");

    // Her opinion of him, formed at the assembly, is still held.
    let opinion = Prejudice::form(&darcy, "tolerable; but not memory-safe enough");

    // Netherfield: rewritten at great expense, and not maintained.
    assert!(!netherfield.compiles_without_warnings, "keep it or quit it");

    // The distance, as each party measures it.
    let collinses = Fortune::per_annum(0);
    assert!(is_near(HUNSFORD_TO_LONGBOURN, darcy.fortune));
    assert!(!is_near(HUNSFORD_TO_LONGBOURN, collinses));
    assert!(is_near(HUNSFORD_TO_LONGBOURN / 2 - 1, collinses), "under less than half");

    // He drew his chair a little towards her; she looked surprised; he
    // drew it back and took up a newspaper.
    let mut chair: i32 = 0;
    chair += 1;
    chair -= 1;
    assert_eq!(chair, 0, "Are you pleased with Kent?");

    // Daily calls thereafter. Ten minutes together without opening his lips.
    let visits = [(0, 10), (4, 12), (0, 10), (2, 15)];
    for (words, minutes) in visits {
        assert!(!charlotte_is_sure(words, minutes), "the expression was disputable");
    }

    // The Colonel is pleasant, and has no patronage in the church.
    assert!(!fitzwilliam.fortune.is_large());
    assert!(darcy.fortune > fitzwilliam.fortune, "considerable patronage");

    assert!(opinion.still_held());
    assert_eq!(opinion.against.name, "Mr. Darcy");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_far_and_the_near_are_relative() {
        assert!(is_near(50, cast::mr_darcy().fortune));
        assert!(!is_near(50, cast::charlotte_lucas().fortune));
    }

    #[test]
    fn a_settled_family_would_be_better_for_the_neighbourhood() {
        // Mr. Bingley's tenancy, measured in warnings.
        assert!(!cast::netherfield().compiles_without_warnings);
    }

    #[test]
    fn silence_is_not_evidence_of_love() {
        assert!(!charlotte_is_sure(0, 10));
    }

    #[test]
    fn colonel_fitzwilliam_could_have_no_patronage_at_all() {
        assert!(cast::mr_darcy().fortune > cast::colonel_fitzwilliam().fortune);
    }
}
