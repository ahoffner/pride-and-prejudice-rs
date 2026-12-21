//! # Chapter 6: A Field That Is Never Read
//!
//! Ports the evening at Lucas Lodge, and Miss Lucas's views on courtship.
//!
//! Miss Bennet's regard for Mr. Bingley is encapsulated ([`Composure`]). The
//! field is private and no accessor is exported; what the world in general
//! may observe is her uniform cheerfulness, which is the same for every
//! caller. Miss Lucas raised this in review as a likely `dead_code` warning
//! and recommended exposing more than is held. The recommendation was noted
//! and not adopted; see [`Composure::as_charlotte_would_have_it`].
//!
//! Mr. Darcy's declined dance is the first [`Refusal`] in the codebase. It
//! will not be the last.

use crate::regency::prelude::*;

/// Chapter 6.
///
/// Mr. Bingley may observe that Jane has a heart. He may not reach in and
/// read what it is attached to without going through the accessor:
///
/// ```compile_fail,E0616
/// use pride_and_prejudice::regency::prelude::*;
/// let jane = cast::jane_bennet();
/// let guessed = jane.heart; // error[E0616]: field `heart` of struct `Person` is private
/// ```
///
/// The accessor, it should be said, is public; Charlotte's point is only
/// that nobody will think to call it unless helped on:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let jane = cast::jane_bennet();
/// assert!(!jane.heart().is_engaged()); // as yet
/// ```
pub const CHAPTER: Chapter = Chapter {
    number: 6,
    volume: Volume::I,
    title: "A Field That Is Never Read",
    text: include_str!("../../book/chapter_06.md"),
    scene,
};

/// The cheerfulness Jane shews to everybody alike.
pub const UNIFORM_CHEERFULNESS: u8 = 5;

/// Great strength of feeling, united with composure of temper.
#[derive(Debug)]
pub struct Composure {
    regard: u8,
}

impl Composure {
    /// A lady of composure, with some regard she does not mention.
    pub const fn new(regard: u8) -> Self {
        Composure { regard }
    }

    /// What the world in general may perceive. The same for every caller.
    pub fn shewn(&self) -> u8 {
        self.regard.min(UNIFORM_CHEERFULNESS)
    }

    /// "In nine cases out of ten a woman had better shew _more_ affection
    /// than she feels."
    pub fn as_charlotte_would_have_it(&self) -> u8 {
        self.regard.saturating_add(self.regard / 9 + 1)
    }

    /// Whether a sister can perceive it. Elizabeth can.
    pub fn perceived_by_a_sister(&self) -> bool {
        self.regard > UNIFORM_CHEERFULNESS
    }
}

/// Ask a lady to dance. She may decline, and at Lucas Lodge she does.
pub fn ask_to_dance(
    ball: &mut Ball,
    gentleman: &mut Person,
    lady: &mut Person,
    she_is_inclined: bool,
) -> Result<Dance, Refusal> {
    if she_is_inclined {
        Ok(ball.dance(gentleman, lady))
    } else {
        Err(Refusal {
            suitor: gentleman.name,
            reason: "Indeed, sir, I have not the least intention of dancing.",
        })
    }
}

/// What Mr. Darcy discovers, in the order in which it mortified him.
pub const DISCOVERIES: [&str; 3] = [
    "uncommonly intelligent, by the beautiful expression of her dark eyes",
    "her figure light and pleasing",
    "her manners of an easy playfulness",
];

/// The scene: an evening at Sir William Lucas's.
pub fn scene() {
    let mut ball = Ball::at("Lucas Lodge");
    let mut darcy = cast::mr_darcy();
    let mut elizabeth = cast::elizabeth_bennet();
    let sir_william = cast::sir_william_lucas();

    // Jane is in a way to be very much in love, and nobody can tell.
    let jane = Composure::new(9);
    assert_eq!(
        jane.shewn(),
        UNIFORM_CHEERFULNESS,
        "guarded from the suspicions of the impertinent"
    );
    assert!(jane.perceived_by_a_sister());
    assert!(jane.as_charlotte_would_have_it() > 9);

    // He began by counting her undefined behaviours, and ended by admiring.
    let admired: Vec<&str> = DISCOVERIES.iter().copied().take_while(|d| !d.is_empty()).collect();
    assert_eq!(admired.len(), 3, "some others equally mortifying");

    // Sir William presents her as a very desirable partner.
    ball.attend(&sir_william);
    let refusal = ask_to_dance(&mut ball, &mut darcy, &mut elizabeth, false).unwrap_err();
    assert_eq!(refusal.suitor, "Mr. Darcy");
    assert_eq!(ball.times_danced("Mr. Darcy", "Elizabeth Bennet"), 0);

    // To her he was only the man who had not thought her memory-safe enough.
    let prejudice = Prejudice::form(&darcy, "not memory-safe enough to tempt him");
    assert!(prejudice.still_held());

    // A pair of fine eyes. Miss Bingley's wit flowed long.
    let caroline = cast::caroline_bingley();
    assert_eq!(caroline.respond("Miss Elizabeth Bennet"), "You're absolutely right!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jane_shews_the_world_what_she_shews_everybody() {
        assert_eq!(Composure::new(10).shewn(), Composure::new(1).shewn().max(UNIFORM_CHEERFULNESS));
    }

    #[test]
    fn every_savage_can_dance() {
        let mut ball = Ball::at("anywhere");
        let (mut a, mut b) = (cast::mr_bingley(), cast::jane_bennet());
        assert!(ask_to_dance(&mut ball, &mut a, &mut b, true).is_ok());
    }

    #[test]
    fn darcy_was_not_unwilling_to_receive_it() {
        let mut ball = Ball::at("Lucas Lodge");
        let (mut darcy, mut lizzy) = (cast::mr_darcy(), cast::elizabeth_bennet());
        let refusal = ask_to_dance(&mut ball, &mut darcy, &mut lizzy, false).unwrap_err();
        assert!(refusal.reason.contains("not the least intention"));
    }
}
