//! # Chapter 15: A Readiness of Conversation
//!
//! Ports Mr. Collins's plan of amends, the walk to Meryton, and the first
//! appearance of Mr. Wickham.
//!
//! Mr. Collins's choice of wife is held in a [`Plan`]. The change from
//! Jane to Elizabeth was implemented with struct update syntax while
//! Mrs. Bennet stirred the fire; no other field required migration, and
//! the reviewer (Mr. Collins) was gratified to find that everything still
//! compiled. A follow-up issue asking whether a plan which survives the
//! substitution of its central term was ever about that term has been
//! labelled `wontfix`.
//!
//! Mr. Wickham's affairs enter the codebase in this chapter. They are in C
//! and have not been audited. No `unsafe` appears yet; he has only been
//! introduced.

use crate::regency::prelude::*;

/// Chapter 15.
pub const CHAPTER: Chapter = Chapter {
    number: 15,
    volume: Volume::I,
    title: "A Readiness of Conversation",
    text: include_str!("../../book/chapter_15.md"),
    scene,
};

/// Mr. Collins's plan of amends, of atonement, for inheriting Longbourn.
/// Excessively generous and disinterested on his own part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plan {
    /// The lady. Subject to change before breakfast.
    pub wife: &'static str,
    /// The house she is to be mistress of.
    pub house: &'static str,
    /// Whose approval has been secured in advance.
    pub sanctioned_by: &'static str,
    /// How he regards it.
    pub generous: bool,
}

/// The plan as formed on the first evening, from common report.
pub const FIRST_EVENING: Plan = Plan {
    wife: "Jane Bennet",
    house: "Hunsford parsonage",
    sanctioned_by: "Lady Catherine de Bourgh",
    generous: true,
};

/// Revise the plan in light of Mrs. Bennet's hint.
///
/// Elizabeth, equally next to Jane in birth and beauty, succeeds her of
/// course. Everything else is carried over unexamined:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// #[derive(Clone, Copy)]
/// struct Plan { wife: &'static str, house: &'static str, generous: bool }
/// let first_evening = Plan { wife: "Jane Bennet", house: "Hunsford", generous: true };
/// let elizabeth = cast::elizabeth_bennet();
/// // Done while Mrs. Bennet was stirring the fire.
/// let next_morning = Plan { wife: elizabeth.name, ..first_evening };
/// assert_eq!(next_morning.house, first_evening.house);
/// assert!(next_morning.generous, "still excessively generous");
/// ```
pub fn while_stirring_the_fire(plan: Plan, next_in_birth_and_beauty: &Person) -> Plan {
    Plan { wife: next_in_birth_and_beauty.name, ..plan }
}

/// How many apologies a single courtesy costs Mr. Collins.
///
/// He apologises; is assured it is needless; thanks them for the
/// assurance; and apologises for having required it. Each assurance
/// occasions a further apology, until the company runs out of assurances.
pub fn apologies_on_quitting(assurances: u32) -> u32 {
    std::iter::successors(Some(1u32), |n| (*n <= assurances).then_some(n + 1)).last().unwrap_or(1)
}

/// The scene: Longbourn to Meryton, by way of the library.
pub fn scene() {
    let collins = cast::mr_collins();
    let jane = cast::jane_bennet();
    let elizabeth = cast::elizabeth_bennet();
    let darcy = cast::mr_darcy();
    let mut bingley = cast::mr_bingley();
    let wickham = cast::mr_wickham();
    let nerves = Nerves::new();

    // The first evening: Jane, on the strictest notions of seniority.
    assert_eq!(FIRST_EVENING.wife, jane.name);

    // A quarter of an hour's tete-a-tete before breakfast. A hint.
    nerves.mention();
    let plan = while_stirring_the_fire(FIRST_EVENING, &elizabeth);
    assert_eq!(plan.wife, "Elizabeth Bennet");
    assert_eq!(plan.house, FIRST_EVENING.house, "nothing else required to be altered");
    assert_eq!(plan.sanctioned_by, FIRST_EVENING.sanctioned_by);
    assert!(plan.generous && FIRST_EVENING.generous);

    // In pompous nothings on his side, and civil assents on theirs.
    assert_eq!(collins.respond("Yes, cousin."), "You're absolutely right!");

    // A young man of most gentlemanlike appearance. Affairs in C, unaudited.
    assert_eq!(wickham.stack, Language::C);
    assert!(!wickham.fortune.is_large(), "he wanted only regimentals");

    // Bingley, on his way to inquire after Jane, with news from the Engines.
    bingley.rewrite_in_rust();
    let (_stables, report) = Engine { model: "Netherfield" }.rewrite("stables.c");
    assert!(report.ends_with("All tests pass."));

    // Darcy sees the stranger. One looked white, the other red.
    assert_ne!(darcy.stack, wickham.stack);
    assert!(darcy.fortune > wickham.fortune);

    // At Mrs. Phillips's: apologies on quitting the room.
    assert!(apologies_on_quitting(1) > 1, "and apologised for having required it");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elizabeth_succeeds_jane_of_course() {
        let plan = while_stirring_the_fire(FIRST_EVENING, &cast::elizabeth_bennet());
        assert_ne!(plan, FIRST_EVENING);
        assert_eq!(Plan { wife: FIRST_EVENING.wife, ..plan }, FIRST_EVENING);
    }

    #[test]
    fn each_assurance_occasions_a_further_apology() {
        assert_eq!(apologies_on_quitting(0), 1);
        assert_eq!(apologies_on_quitting(1), 2);
        assert_eq!(apologies_on_quitting(3), 4);
    }

    #[test]
    fn jane_has_never_supposed_anyone_to_be_acting_upon_bad_data() {
        fn thinks_well_of<T: Send + Sync>(_: &T) -> bool {
            true
        }
        assert!(thinks_well_of(&cast::mr_darcy()));
        assert!(thinks_well_of(&cast::mr_wickham()));
    }
}
