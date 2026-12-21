//! # Chapter 61: A Clean Build
//!
//! Ports the epilogue, and closes the migration.
//!
//! Not every party was migrated. Longbourn remains in C, and still builds
//! with warnings, and its maintainer still finds this restful; we have
//! recorded it as a known issue and do not expect to fix it. The Wickhams
//! remain in C, unaudited. Everyone else who wished to move has moved, by
//! hand where it mattered. Lydia has been removed from Kitty's dependency
//! graph, which fixed Kitty and did not affect Lydia.
//!
//! With this chapter the crate builds with zero warnings, passes Clippy
//! with `-D warnings`, and contains no `unsafe`. We have nothing further to
//! add, and are grateful to the persons who brought her into Derbyshire.

use crate::regency::prelude::*;

/// Chapter 61.
pub const CHAPTER: Chapter = Chapter {
    number: 61,
    volume: Volume::III,
    title: "A Clean Build",
    text: include_str!("../../book/chapter_61.md"),
    scene,
};

/// The bills of Mr. and Mrs. Wickham, in pounds, one for each change of
/// quarters.
///
/// This iterator never returns `None`. Callers must bound it with
/// [`Iterator::take`], which Jane and Elizabeth do out of their own
/// private expences.
pub fn wickhams_bills() -> impl Iterator<Item = u32> {
    // "always moving from place to place in quest of a cheap situation,
    // and always spending more than they ought."
    std::iter::repeat(100).zip(1..).map(|(bill, quarters)| bill + quarters % 3 * 25)
}

/// Kitty's improvement: she no longer borrows her character from Lydia.
///
/// The old Kitty held a reference to Lydia's example, and so could not
/// survive Lydia's removal to the North:
///
/// ```compile_fail,E0505
/// use pride_and_prejudice::regency::prelude::*;
/// let lydia = cast::lydia_bennet();
/// let kittys_example = &lydia;
/// let newcastle = (lydia, cast::mr_wickham()); // error[E0505]: cannot move out of `lydia` because it is borrowed
/// assert_eq!(kittys_example.name, "Lydia Bennet");
/// ```
///
/// Spending the chief of her time with her two elder sisters, she now owns
/// her own:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let lydia = cast::lydia_bennet();
/// let kitty = cast::kitty_bennet();
/// let newcastle = (lydia, cast::mr_wickham());
/// assert_eq!(kitty.name, "Kitty Bennet");
/// assert_eq!(newcastle.1.name, "Mr. Wickham");
/// ```
pub fn kitty_after_the_removal_of_lydia() -> Person {
    cast::kitty_bennet()
}

/// Who migrated, and who stayed in C.
pub fn migration_report() -> Vec<(&'static str, Language)> {
    let mut elizabeth = cast::elizabeth_bennet();
    let mut kitty = kitty_after_the_removal_of_lydia();
    let mut bingley = cast::mr_bingley();
    let mut jane = cast::jane_bennet();
    // Elizabeth: by hand, without an Engine, the better part of a year.
    elizabeth.rewrite_in_rust();
    // Kitty: in society so superior to what she had generally known.
    kitty.rewrite_in_rust();
    // The Bingleys: already in Rust, and reviewed by Darcy before he signed.
    bingley.rewrite_in_rust();
    jane.rewrite_in_rust();

    [
        elizabeth,
        jane,
        bingley,
        kitty,
        cast::mary_bennet(),
        cast::mr_bennet(),
        cast::mrs_bennet(),
        cast::lydia_bennet(),
        cast::mr_wickham(),
        cast::lady_catherine(),
        cast::mr_collins(),
    ]
    .iter()
    .map(|p| (p.name, p.stack))
    .collect()
}

/// The scene: the epilogue, and the build.
pub fn scene() {
    let mut darcy = cast::mr_darcy();
    let mut elizabeth = cast::elizabeth_bennet();
    let mrs_bennet = Nerves::new();
    let longbourn = cast::longbourn();
    let pemberley = cast::pemberley();

    let marriage = marry(
        propose(&mut darcy, &mut elizabeth, Answer::Yes)
            .expect("happy for all her maternal feelings"),
    );
    assert_eq!(marriage.parties, ("Mr. Darcy", "Elizabeth Bennet"));

    // "Occasionally nervous and invariably silly."
    mrs_bennet.mention();
    assert!(mrs_bennet.flutters() > 0);

    // Who migrated, and who stayed.
    let report = migration_report();
    let in_rust = |name| report.iter().any(|&(n, s)| n == name && s == Language::Rust);
    assert!(in_rust("Elizabeth Bennet") && in_rust("Jane Bennet") && in_rust("Kitty Bennet"));
    assert!(!in_rust("Mary Bennet") && !in_rust("Mr. Bennet") && !in_rust("Mr. Wickham"));
    assert!(!in_rust("Lady Catherine de Bourgh"), "she condescended to visit; not to migrate");

    // Wickham's debts recur. Jane and Elizabeth bound them.
    let relief: u32 = wickhams_bills().take(4).sum();
    assert!(relief > 0);

    // Lady Catherine waits on them at Pemberley, and finds no fault in it,
    // which she attributes to her own advice.
    let her_ladyship = cast::lady_catherine();
    let her_advice = Letter::new(her_ladyship.name, darcy.name, "language so very abusive");
    assert!(!her_advice.read().is_empty(), "by Elizabeth's persuasion, he overlooked the offence");
    assert_eq!(her_ladyship.stack, Language::Cpp);

    // Longbourn is a known issue. Pemberley is clean.
    assert!(!longbourn.compiles_without_warnings, "Mr. Bennet finds this restful");
    assert!(pemberley.compiles_without_warnings, "Ship it.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longbourn_stays_in_c() {
        assert_eq!(cast::mr_bennet().stack, Language::C);
        assert!(!cast::longbourn().compiles_without_warnings);
    }

    #[test]
    fn mary_has_more_time_for_clippy_and_clippy_has_nothing_to_say_to_her() {
        let mary = cast::mary_bennet();
        assert!(!mary.is_rewritten(), "Clippy reads nothing but Rust");
    }

    #[test]
    fn wickhams_debts_keep_recurring() {
        assert_eq!(wickhams_bills().take(1_000).count(), 1_000);
        assert!(wickhams_bills().take(1_000).all(|bill| bill >= 100));
    }

    #[test]
    fn kitty_no_longer_breaks_whenever_lydia_does() {
        let lydia = cast::lydia_bennet();
        let kitty = kitty_after_the_removal_of_lydia();
        let newcastle = (lydia, cast::mr_wickham());
        assert_eq!(newcastle.0.name, "Lydia Bennet");
        assert_eq!(kitty.name, "Kitty Bennet");
    }

    #[test]
    fn the_persons_who_brought_her_into_derbyshire() {
        assert_eq!(cast::mr_gardiner().stack, Language::Rust);
        assert_eq!(cast::mr_gardiner().rank, Rank::Trade);
        assert!(cast::pemberley().compiles_without_warnings);
    }
}
