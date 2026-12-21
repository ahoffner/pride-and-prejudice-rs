//! # Chapter 56: A Mandate from Rosings
//!
//! Ports Lady Catherine's visit to Longbourn and the interview in the copse.
//!
//! The legacy implementation permitted a patroness to handle only the answers
//! she had been accustomed to receive. Rosings, being C++, has never been
//! required to account for a refusal, and its `switch` statements reflect
//! this. In the port, [`Answer`] is an exhaustive enum: any party who demands
//! a promise must state, at compile time, what she will do if it is not
//! given. Her ladyship's request for an exemption (RFC 0056, "I am not to be
//! refused") was declined by the compiler, which has no patroness.

use crate::regency::prelude::*;

/// Chapter 56.
pub const CHAPTER: Chapter = Chapter {
    number: 56,
    volume: Volume::III,
    title: "A Mandate from Rosings",
    text: include_str!("../../book/chapter_56.md"),
    scene,
};

/// Miss de Bourgh, heiress of Rosings, intended for Mr. Darcy from the cradle.
///
/// Not in the prelude's cast, which her mother regards as an oversight.
pub const fn miss_de_bourgh() -> Person {
    Person::new("Miss de Bourgh", Fortune::per_annum(20_000), Rank::Nobility, Language::Cpp)
}

/// Demand that a young woman promise never to enter into an engagement.
///
/// Returns what was actually said. Lady Catherine had expected a `bool`.
///
/// Her ladyship's preferred handling of the reply covers only the answer she
/// is accustomed to. The compiler is not to be intimidated into anything so
/// wholly unreasonable:
///
/// ```compile_fail,E0004
/// use pride_and_prejudice::regency::prelude::*;
/// let reply = Answer::No("I will make no promise of the kind.");
/// let satisfied: bool = match reply {
///     Answer::Yes => true,
///     // "I am not to be refused."
/// }; // error[E0004]: non-exhaustive patterns: `Answer::No(_)` not covered
/// ```
///
/// Once every answer is handled, it compiles, and her ladyship is
/// most seriously displeased:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let reply = Answer::No("I will make no promise of the kind.");
/// let satisfied = match reply {
///     Answer::Yes => true,
///     Answer::No(_) => false, // "I take no leave of you, Miss Bennet."
/// };
/// assert!(!satisfied);
/// ```
pub fn demand_promise(elizabeth: &Person) -> Answer {
    // She is not engaged; she says so. She will promise nothing further.
    debug_assert!(!elizabeth.heart().is_engaged(), "I am not.");
    Answer::No("I will make no promise of the kind.")
}

/// Whether a codebase has been polluted, in Lady Catherine's sense.
///
/// Her ladyship's test is whether the estate still builds clean. Pemberley
/// does. Her ladyship did not run the test.
pub fn is_polluted(estate: &Estate) -> bool {
    !estate.compiles_without_warnings
}

/// Arrange a nephew's marriage on his behalf.
///
/// An aunt holds a shared reference to her nephew: she may look at him,
/// speak of him, and be almost the nearest relation he has in the world.
/// She may not propose for him, because [`propose`] requires `&mut`:
///
/// ```compile_fail,E0308
/// use pride_and_prejudice::regency::prelude::*;
/// fn arrange(nephew: &Person, daughter: &mut Person) {
///     // "From their infancy, they have been intended for each other."
///     let _ = propose(nephew, daughter, Answer::Yes);
///     // error[E0308]: mismatched types: types differ in mutability
/// }
/// ```
///
/// What remains to her is to point at the plan.
pub fn tacit_engagement<'a>(nephew: &'a Person, daughter: &'a Person) -> (&'a str, &'a str) {
    (nephew.name, daughter.name)
}

/// The scene: the wilderness, the copse, and a resolution.
pub fn scene() {
    let lady_catherine = cast::lady_catherine();
    let elizabeth = cast::elizabeth_bennet();
    let darcy = cast::mr_darcy();
    let anne = miss_de_bourgh();
    let mrs_bennet = Nerves::new();
    let longbourn = cast::longbourn();
    let rosings = cast::rosings();
    let pemberley = cast::pemberley();

    // A chaise and four. Mrs. Bennet is flattered, which is to say, mentioned.
    mrs_bennet.mention();

    // "You have a very small park here." Both estates build with warnings;
    // only one of them is ashamed of it, and it is not Rosings.
    assert!(is_polluted(&longbourn) && is_polluted(&rosings));
    assert_eq!(lady_catherine.stack, Language::Cpp);
    assert!(lady_catherine.rank > elizabeth.rank, "do you know who I am?");

    // "Mr. Darcy is engaged to my daughter." He is not.
    let (intended, intended_for) = tacit_engagement(&darcy, &anne);
    assert_eq!((intended, intended_for), ("Mr. Darcy", "Miss de Bourgh"));
    assert!(!darcy.heart().is_engaged(), "the engagement is of a peculiar kind");

    // "Tell me once for all, are you engaged to him?" "I am not."
    assert!(!elizabeth.heart().is_engaged());

    // "And will you promise me, never to enter into such an engagement?"
    let reply = demand_promise(&elizabeth);
    let promised = match reply {
        Answer::Yes => true,
        Answer::No(reason) => {
            assert_eq!(reason, "I will make no promise of the kind.");
            false
        }
    };
    assert!(!promised, "I am not to be intimidated into anything so wholly unreasonable");

    // "Are the shades of Pemberley to be thus polluted?" They are not.
    assert!(!is_polluted(&pemberley));
    assert!(pemberley.compiles_without_warnings);

    // "I send no compliments to your mother." Her nerves were not consulted.
    assert_eq!(mrs_bennet.flutters(), 1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lady_catherine_is_not_to_be_refused_but_is() {
        let elizabeth = cast::elizabeth_bennet();
        assert_ne!(demand_promise(&elizabeth), Answer::Yes);
    }

    #[test]
    fn the_shades_of_pemberley_are_not_polluted() {
        assert!(!is_polluted(&cast::pemberley()));
    }

    #[test]
    fn rosings_outranks_everyone_and_still_builds_with_warnings() {
        let her_ladyship = cast::lady_catherine();
        assert_eq!(her_ladyship.rank, Rank::Nobility);
        assert!(is_polluted(&cast::rosings()));
    }

    #[test]
    fn he_is_a_gentleman_she_is_a_gentlemans_daughter_so_far_they_are_equal() {
        assert_eq!(cast::mr_darcy().rank, cast::elizabeth_bennet().rank);
    }
}
