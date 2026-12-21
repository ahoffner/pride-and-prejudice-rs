//! # Chapter 53: The Heart Is a Private Field
//!
//! Ports the departure of the Wickhams and the return of the Netherfield
//! party.
//!
//! Reviewers asked why Mr. Darcy's feelings cannot be observed directly
//! during the morning call. This is intended. `Person::heart` is a private
//! field; the public accessor reports only what has been formally
//! committed, and nothing has. Elizabeth's attempts to read it from
//! outside the module are rejected at compile time, which is consistent
//! with the legacy behaviour ("How Mr. Darcy looked, therefore, she could
//! not tell"). Netherfield's Engines report the house ready. Mrs. Nicholls
//! has aired the beds regardless.

use crate::regency::prelude::*;

/// Chapter 53.
pub const CHAPTER: Chapter = Chapter {
    number: 53,
    volume: Volume::III,
    title: "The Heart Is a Private Field",
    text: include_str!("../../book/chapter_53.md"),
    scene,
};

/// Covers at Mrs. Bennet's table once Mrs. Long and the Gouldings are asked.
pub const TABLE_WITHOUT_HIM: u8 = 13;

/// Whether a dinner is good enough for a man of ten thousand a year.
///
/// Anything less than two courses is not.
pub fn good_enough_for(man: &Person, courses: u8) -> bool {
    !man.fortune.is_large() || courses >= 2
}

/// Ask Netherfield whether it is ready, and believe it.
///
/// Returns what the Engine says. Mrs. Nicholls, who has been told twice,
/// does not call this function.
pub fn is_the_house_ready(engine: &Engine) -> bool {
    let (_, summary) = engine.rewrite("netherfield, after a twelvemonth shut up");
    summary.ends_with("All tests pass.")
}

/// The scene: Netherfield's chimneys smoke again.
///
/// Elizabeth would give a great deal to know what he feels. She may not
/// read it from where she sits:
///
/// ```compile_fail,E0616
/// use pride_and_prejudice::regency::prelude::*;
/// let darcy = cast::mr_darcy();
/// // She raised her eyes to his face...
/// let feeling = darcy.heart.attached_to();
/// // error[E0616]: field `heart` of struct `Person` is private
/// assert_eq!(feeling, Some("Elizabeth Bennet"));
/// ```
///
/// The public accessor is permitted, and tells her exactly as much as his
/// silence does:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let darcy = cast::mr_darcy();
/// assert_eq!(darcy.heart().attached_to(), None); // "Yet why did he come?"
/// ```
pub fn scene() {
    let lydia = cast::lydia_bennet();
    let bingley = cast::mr_bingley();
    let darcy = cast::mr_darcy();
    let jane = cast::jane_bennet();
    let nerves = Nerves::new();
    let netherfield = cast::netherfield();

    // "Not these two or three years, perhaps." Mrs. Bennet is very dull.
    let newcastle = [lydia]; // moved north; Mrs. Bennet keeps no reference
    assert_eq!(newcastle.len(), 1);
    for _ in 0..3 {
        nerves.mention();
    }
    assert!(nerves.flutters() <= 4, "which her family could only regard as very low indeed");

    // The Engines in the cellars are running again.
    let engines = Engine { model: "Netherfield cellar automaton, No. 2" };
    assert!(is_the_house_ready(&engines));
    assert!(is_the_house_ready(&engines), "twice reported ready");
    assert!(!netherfield.compiles_without_warnings, "Mrs. Nicholls airs the beds herself");

    // Mrs. Bennet sees him from her dressing-room window.
    // The nerves revive on sight of the paddock.
    nerves.mention();
    nerves.mention();

    // Darcy says scarcely anything. His heart is not to be read from without.
    assert_eq!(darcy.heart().attached_to(), None);
    assert!(!darcy.heart().is_engaged(), "nothing has been committed");

    // Every five minutes seemed to be giving her more of his attention.
    let attention: u32 = (1..=6).map(|five_minutes| five_minutes * 5).sum();
    assert!(attention > 0);
    assert!(!jane.heart().is_engaged() && !bingley.heart().is_engaged(), "not yet");

    // Nothing less than two courses for one who had ten thousand a year.
    assert!(!good_enough_for(&darcy, 1));
    assert!(good_enough_for(&darcy, 2));
    assert_eq!(TABLE_WITHOUT_HIM + 1, 14, "just room at table for him");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engines_report_the_house_ready_whatever_its_state() {
        let engine = Engine::default();
        assert!(is_the_house_ready(&engine));
    }

    #[test]
    fn one_course_will_do_for_mr_collins() {
        assert!(good_enough_for(&cast::mr_collins(), 1));
    }

    #[test]
    fn longbourn_has_not_been_moved_in_thirty_years() {
        let longbourn = cast::longbourn();
        let address = &longbourn as *const Estate;
        let still_here = &longbourn as *const Estate;
        assert_eq!(address, still_here);
    }
}
