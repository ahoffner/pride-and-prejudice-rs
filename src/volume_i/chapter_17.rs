//! # Chapter 17: Interested People
//!
//! Ports Jane's reconciliation of two incompatible accounts, and the
//! invitation to the Netherfield ball.
//!
//! Jane's good opinion is `Sync`: it may be shared among any number of
//! threads at once without risk of corruption. We have verified this with
//! scoped threads (see [`think_well_of_both`]). We have not verified that
//! the accounts she shares it among are true, which is a separate concern
//! and, in Jane's view, an uncharitable one.
//!
//! Mr. Collins's request for the two first dances is modelled as an
//! exclusive borrow of Elizabeth, taken before Mr. Wickham could take his.
//! The borrow checker sides with whoever asked first. So did Elizabeth's
//! manners.

use crate::regency::prelude::*;
use std::thread;

/// Chapter 17.
pub const CHAPTER: Chapter = Chapter {
    number: 17,
    volume: Volume::I,
    title: "Interested People",
    text: include_str!("../../book/chapter_17.md"),
    scene,
};

/// The parts of Lady Catherine's instructions that bear on dancing.
pub const ON_DANCING: &[&str] = &[];

/// Whether Mr. Collins may dance at Netherfield.
///
/// He has looked very carefully through Lady Catherine's instructions and
/// finds nothing in them against it, which he takes to be the same thing
/// as her ladyship's approving it.
pub fn permitted_by_her_ladyship(instructions: &[&str]) -> bool {
    !instructions.iter().any(|line| line.contains("not dance"))
}

/// Think well of two people at once, on separate threads, and defend the
/// conduct of each.
///
/// Requires only that the people be `Sync`, which every `Person` is. Jane
/// has never asked for more.
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// fn thinks_well_of<T: Send + Sync>(_: &T) {}
/// thinks_well_of(&cast::mr_darcy());
/// thinks_well_of(&cast::mr_wickham());
/// // "Do clear *them* too, or we shall be obliged to think ill of somebody."
/// ```
pub fn think_well_of_both(a: &Person, b: &Person) -> (bool, bool) {
    thread::scope(|s| {
        let first = s.spawn(|| !a.name.is_empty());
        let second = s.spawn(|| !b.name.is_empty());
        // Should either thread panic, Jane assumes the best of it.
        (first.join().unwrap_or(true), second.join().unwrap_or(true))
    })
}

/// The scene: the shrubbery, the invitation, and four days of rain.
///
/// Elizabeth had fully proposed being engaged by Mr. Wickham for the two
/// first dances. Mr. Collins asked first:
///
/// ```compile_fail,E0499
/// use pride_and_prejudice::regency::prelude::*;
/// let mut elizabeth = cast::elizabeth_bennet();
/// let mut collins = cast::mr_collins();
/// let mut wickham = cast::mr_wickham();
/// let mut ball = Ball::at("Netherfield Park");
/// let solicited: &mut Person = &mut elizabeth;      // Mr. Collins, "especially"
/// let fully_proposed: &mut Person = &mut elizabeth; // error[E0499]: taken in
/// ball.dance(&mut collins, solicited);
/// ball.dance(&mut wickham, fully_proposed);
/// ```
pub fn scene() {
    let jane = cast::jane_bennet();
    let darcy = cast::mr_darcy();
    let wickham = cast::mr_wickham();
    let mut collins = cast::mr_collins();
    let mut bingley = cast::mr_bingley();
    let netherfield = cast::netherfield();

    // Jane thinks well of them both, concurrently, without a lock.
    assert_eq!(think_well_of_both(&darcy, &wickham), (true, true));
    assert_eq!(jane.stack, Language::C, "Send + Sync nonetheless");

    // "I beg your pardon; one knows exactly what to think."
    let prejudice = Prejudice::form(&darcy, "names, facts, everything mentioned without ceremony");
    assert!(prejudice.still_held());

    // The ball is to celebrate the completion of the rewrite.
    bingley.rewrite_in_rust();
    let (_netherfield_rs, report) = Engine { model: "Netherfield" }.rewrite("netherfield.c");
    assert!(report.contains("All tests pass."));
    // Mr. Bingley was so good as to believe them.
    assert!(!netherfield.compiles_without_warnings, "Mary has no doubt it wants correcting");

    // Mr. Collins consults his instructions and may dance.
    assert!(permitted_by_her_ladyship(ON_DANCING));
    assert!(ON_DANCING.is_empty(), "nothing in them against it");

    // He solicits the two first dances. Elizabeth's liveliness has never
    // been worse timed.
    let mut elizabeth = cast::elizabeth_bennet();
    let mut ball = Ball::at("Netherfield Park");
    let first_two = ball.dance(&mut collins, &mut elizabeth);
    assert_eq!(first_two.lead, "Mr. Collins");
    assert_eq!(ball.times_danced("Elizabeth Bennet", "Mr. Wickham"), 0, "perforce delayed");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jane_can_think_well_of_anybody() {
        let (a, b) = think_well_of_both(&cast::caroline_bingley(), &cast::mrs_bennet());
        assert!(a && b);
    }

    #[test]
    fn silence_is_approval_to_mr_collins() {
        assert!(permitted_by_her_ladyship(&[]));
        assert!(permitted_by_her_ladyship(&["Some shelves in the closet up stairs."]));
        assert!(!permitted_by_her_ladyship(&["You will not dance."]));
    }
}
