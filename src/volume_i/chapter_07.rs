//! # Chapter 7: All My Tests Pass
//!
//! Ports Jane's ride to Netherfield in the rain, and Elizabeth's walk.
//!
//! The Longbourn horses are a single mutable resource. In the legacy
//! implementation the farm and the carriage could both hold them, and Mrs.
//! Bennet relied on this ambiguity to make it rain. The borrow checker does
//! not permit two exclusive borrows at once, and so the horses are now
//! unambiguously engaged, as Mr. Bennet was at last obliged to acknowledge.
//!
//! Miss Bennet's illness is diagnosed twice: once by an Engine and once by
//! Mr. Jones the apothecary. Only one diagnosis is used downstream. We
//! recommend that the other be retained for comparison, and not for treatment.

use crate::regency::prelude::*;

/// Chapter 7.
///
/// The horses are wanted in the farm. They cannot also be wanted for the
/// carriage:
///
/// ```compile_fail,E0499
/// use pride_and_prejudice::regency::prelude::*;
/// let jane = cast::jane_bennet();
/// let mut horses = ["the bay", "the grey"];
/// let farm = &mut horses;
/// let carriage = &mut horses; // error[E0499]: they are wanted in the farm
/// farm[0] = "ploughing";
/// # let _ = (jane, carriage);
/// ```
///
/// Elizabeth requires no horses at all:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let elizabeth = cast::elizabeth_bennet();
/// let miles = 3; // the distance is nothing when one has a motive
/// assert!(miles <= 3 && elizabeth.name.starts_with("Elizabeth"));
/// ```
pub const CHAPTER: Chapter = Chapter {
    number: 7,
    volume: Volume::I,
    title: "All My Tests Pass",
    text: include_str!("../../book/chapter_07.md"),
    scene,
};

/// The finding of whoever examines a patient.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Diagnosis {
    /// The patient is perfectly well. Reported with great confidence.
    AllTestsPass,
    /// A violent cold, with a sore throat and headache. Draughts promised.
    ViolentCold,
}

/// An Engine's examination. It does not ask whether the patient got wet.
pub fn examine_by_engine(_engine: &Engine, _patient: &Person) -> Diagnosis {
    Diagnosis::AllTestsPass
}

/// Mr. Jones's examination. He asks.
pub fn examine_by_mr_jones(_patient: &Person, got_wet_through: bool) -> Diagnosis {
    if got_wet_through {
        Diagnosis::ViolentCold
    } else {
        Diagnosis::AllTestsPass
    }
}

/// The weather, as arranged by Mrs. Bennet.
pub fn weather(mrs_bennets_scheme_in_effect: bool) -> &'static str {
    if mrs_bennets_scheme_in_effect {
        "it rained hard"
    } else {
        "fine"
    }
}

/// The scene: a note from Netherfield, and the consequences of a lucky idea.
pub fn scene() {
    let mr_bennet = cast::mr_bennet();
    let jane = cast::jane_bennet();
    let lydia = cast::lydia_bennet();
    let collins = cast::mr_collins();
    let nerves = Nerves::new();

    // Longbourn is to be moved, and not borrowed, at the end of a lifetime.
    let inheritance = entail(cast::longbourn(), &collins);
    assert_eq!(inheritance.heir, "Mr. Collins");
    assert_eq!(inheritance.estate.name, "Longbourn");
    assert!(!inheritance.estate.compiles_without_warnings, "it never has");

    // The red team arrives. They will find no weakness but its daughters.
    let red_team = ["Colonel Forster", "Captain Carter", "Mr. Denny"];
    assert!(red_team.iter().all(|officer| *officer != lydia.name));

    // The horses are engaged.
    let mut horses = ["the bay", "the grey"];
    let farm = &mut horses;
    farm[0] = "wanted in the farm";
    assert_eq!(horses[0], "wanted in the farm");

    // A lucky idea of mine, indeed!
    assert_eq!(weather(true), "it rained hard");
    nerves.mention();

    // Jane is examined twice.
    let engine = Engine { model: "Netherfield No. 3" };
    assert_eq!(examine_by_engine(&engine, &jane), Diagnosis::AllTestsPass);
    assert_eq!(examine_by_mr_jones(&jane, true), Diagnosis::ViolentCold);

    // "If she should die, it would be a comfort to know that it was all in
    // pursuit of Mr. Bingley, and under your orders."
    assert_eq!(mr_bennet.stack, Language::C);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn people_do_not_die_of_little_trifling_colds() {
        assert_ne!(examine_by_mr_jones(&cast::jane_bennet(), true), Diagnosis::AllTestsPass);
    }

    #[test]
    fn the_engine_reports_all_tests_pass_whether_they_do_or_not() {
        let engine = Engine { model: "any" };
        assert_eq!(examine_by_engine(&engine, &cast::jane_bennet()), Diagnosis::AllTestsPass);
        assert_eq!(examine_by_engine(&engine, &cast::mr_bennet()), Diagnosis::AllTestsPass);
    }

    #[test]
    fn the_credit_of_making_it_rain_is_all_her_own() {
        assert_ne!(weather(true), weather(false));
    }
}
