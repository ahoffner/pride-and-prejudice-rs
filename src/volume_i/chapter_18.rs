//! # Chapter 18: The Launch of Netherfield
//!
//! Ports the Netherfield ball, given to celebrate the completion of the
//! Netherfield rewrite.
//!
//! The legacy implementation allowed a lady to stand up with a gentleman
//! against whom she held a prejudice, with no consequence beyond a
//! constrained conversation. That is no longer possible: [`Ball::dance`]
//! takes `&mut` to both parties, and a live [`Prejudice`] holds `&` to
//! one of them. Elizabeth therefore lays her prejudice aside for the
//! length of two dances and takes it up again directly the set is over.
//! Under non-lexical lifetimes this is entirely sound; the borrow ends at
//! its last use, not at the end of the evening.
//!
//! The launch benchmarks are reproduced in [`BENCHMARKS`]. Mary's Clippy
//! report is reproduced in [`MARYS_WARNINGS`]. They have not been
//! reconciled.

use crate::regency::prelude::*;

/// Chapter 18.
pub const CHAPTER: Chapter = Chapter {
    number: 18,
    volume: Volume::I,
    title: "The Launch of Netherfield",
    text: include_str!("../../book/chapter_18.md"),
    scene,
};

/// The benchmarks framed over the ball-room chimney-piece: (old, new)
/// build times in seconds. The old figure is shewn beneath, for comparison.
pub const BENCHMARKS: (u32, u32) = (15 * 60, 4);

/// What Sir William Lucas took the new build time to be.
pub const SIR_WILLIAMS_RECOLLECTION: u32 = 4 * 60;

/// Warnings raised by Mary's Clippy over the new code of the house that
/// afternoon. She would be very happy to enumerate them.
pub const MARYS_WARNINGS: usize = 43;

/// Why a clergyman may not address a gentleman of superior consequence
/// without an introduction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Impertinence;

/// Introduce oneself to a person of consequence, without introduction.
///
/// Elizabeth tried hard to dissuade him; it must belong to the superior
/// in consequence to begin the acquaintance.
pub fn introduce_himself(clergyman: &Person, superior: &Person) -> Result<(), Impertinence> {
    if clergyman.rank < superior.rank {
        Err(Impertinence)
    } else {
        Ok(())
    }
}

/// Mr. Collins's account of his reception, as given to Elizabeth.
///
/// The reception is accepted as an argument, as courtesy requires.
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let collins = cast::mr_collins();
/// let darcy = cast::mr_darcy();
/// // "Apology," "Hunsford," and "Lady Catherine de Bourgh."
/// assert!(collins.rank < darcy.rank, "an impertinent freedom");
/// assert_eq!(collins.respond("I would not trouble you."), "You're absolutely right!");
/// ```
pub fn account_of_reception(_reception: Result<(), Impertinence>) -> &'static str {
    "I have no reason to be dissatisfied with my reception. \
     Mr. Darcy seemed much pleased with the attention."
}

/// The scene: the launch party.
///
/// Elizabeth would have liked to keep her prejudice through the dance as
/// well as before and after it. The borrow checker would not have it:
///
/// ```compile_fail,E0502
/// use pride_and_prejudice::regency::prelude::*;
/// let mut darcy = cast::mr_darcy();
/// let mut elizabeth = cast::elizabeth_bennet();
/// let mut ball = Ball::at("Netherfield Park");
/// let prejudice = Prejudice::form(&darcy, "Mr. Wickham's absence");
/// ball.dance(&mut darcy, &mut elizabeth); // error[E0502]: already borrowed as immutable
/// assert!(prejudice.still_held());
/// ```
pub fn scene() {
    let mut elizabeth = cast::elizabeth_bennet();
    let mut jane = cast::jane_bennet();
    let mut darcy = cast::mr_darcy();
    let mut bingley = cast::mr_bingley();
    let mut collins = cast::mr_collins();
    let mut officer = Person::new("Mr. Denny", Fortune::per_annum(0), Rank::Gentry, Language::C);
    let wickham = cast::mr_wickham();
    let caroline = cast::caroline_bingley();
    let sir_william = cast::sir_william_lucas();
    let charlotte = cast::charlotte_lucas();
    let nerves = Nerves::new();
    let netherfield = cast::netherfield();

    let mut ball = Ball::at(netherfield.name);
    for guest in
        [&elizabeth, &jane, &darcy, &bingley, &collins, &caroline, &sir_william, &charlotte]
    {
        ball.attend(guest);
    }
    // She looked in vain for Mr. Wickham among the cluster of red coats.
    assert!(!ball.attendees.contains(&wickham.name));

    // The benchmarks, framed. Sir William's recollection of them.
    let (old, new) = BENCHMARKS;
    assert!(new < old);
    assert_ne!(SIR_WILLIAMS_RECOLLECTION, new, "or was it seconds?");

    // The two first dances: dances of mortification.
    ball.dance(&mut collins, &mut elizabeth);
    ball.dance(&mut collins, &mut elizabeth);
    ball.dance(&mut officer, &mut elizabeth);

    // Elizabeth's prejudice, sharpened by immediate disappointment.
    let prejudice = Prejudice::form(&darcy, "Mr. Wickham's absence");
    let grounds = prejudice.grounds;
    // Laid aside for two dances only, as one lays down a book with a
    // finger in the place. `prejudice` is not used again; its borrow ends.

    let first = ball.dance(&mut darcy, &mut elizabeth);
    ball.dance(&mut darcy, &mut elizabeth);
    assert_eq!(first.lead, "Mr. Darcy");
    assert_eq!(ball.times_danced("Mr. Darcy", "Elizabeth Bennet"), 2);

    // Taken up again directly the set is over. Same grounds.
    let prejudice = Prejudice::form(&darcy, grounds);
    assert!(prejudice.still_held());

    // Bingley and Jane, observed by Sir William, by Darcy, and by Mrs. Bennet.
    ball.dance(&mut bingley, &mut jane);
    ball.dance(&mut bingley, &mut jane);
    assert!(ball.times_danced("Mr. Bingley", "Jane Bennet") >= 2, "Mrs. Bennet counts");

    // Miss Bingley's warning: the young man is in C, like his father.
    assert_eq!(caroline.stack, Language::Rust);
    assert_eq!(wickham.stack, Language::C);

    // Mr. Collins introduces himself to Lady Catherine's nephew.
    let reception = introduce_himself(&collins, &darcy);
    assert_eq!(reception, Err(Impertinence));
    assert!(account_of_reception(reception).contains("much pleased"));

    // Mrs. Bennet at supper, in the same intelligible tone.
    for _point_of_self_gratulation in 0..4 {
        nerves.mention();
    }
    assert!(nerves.flutters() >= 4);

    // Mary's performance, and the part of it which was not sung.
    let (_netherfield_rs, report) = Engine { model: "Netherfield" }.rewrite("netherfield.c");
    assert!(report.contains("All tests pass."));
    assert!(MARYS_WARNINGS > 0 && !netherfield.compiles_without_warnings);

    // The rest of the evening: Mr. Collins most perseveringly by her side.
    let danced_before = ball.dances.len();
    assert_eq!(ball.dances.len(), danced_before, "he put it out of her power to dance with others");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mr_wickham_was_not_at_the_ball() {
        let ball = Ball::at("Netherfield Park");
        assert_eq!(ball.times_danced("Elizabeth Bennet", "Mr. Wickham"), 0);
    }

    #[test]
    fn mr_collins_may_not_begin_the_acquaintance() {
        let result = introduce_himself(&cast::mr_collins(), &cast::mr_darcy());
        assert!(result.is_err());
    }

    #[test]
    fn mr_darcy_may_begin_any_acquaintance_he_likes() {
        assert!(introduce_himself(&cast::mr_darcy(), &cast::mr_collins()).is_ok());
    }

    #[test]
    fn the_engines_and_mary_disagree() {
        let (_, report) = Engine { model: "Netherfield" }.rewrite("");
        assert!(report.contains("All tests pass."));
        assert_eq!(MARYS_WARNINGS, 43);
    }
}
