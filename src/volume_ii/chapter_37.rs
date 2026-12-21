//! # Chapter 37: Properly Guarded and Attended
//!
//! Ports the departure of the gentlemen from Rosings, and Lady Catherine's
//! arrangements for the young ladies' journey.
//!
//! Her ladyship's travel policy (forty pages; no recorded exceptions)
//! requires that a young woman of good family be attended by two
//! men-servants. We have ported it faithfully as [`properly_attended`]. We
//! note for the record that Miss Darcy was in full compliance with it at
//! Ramsgate. The policy is retained because removing it was not in scope,
//! and because nobody wished to be the one to tell her ladyship.
//!
//! Elizabeth's departure date is immutable. Her ladyship tried to assign
//! to it. See [`scene`].

use crate::regency::prelude::*;

/// Chapter 37.
pub const CHAPTER: Chapter = Chapter {
    number: 37,
    volume: Volume::II,
    title: "Properly Guarded and Attended",
    text: include_str!("../../book/chapter_37.md"),
    scene,
};

/// Men-servants required by the Rosings policy for young women travelling.
pub const REQUIRED_MEN_SERVANTS: u8 = 2;

/// Whether a young woman is "properly guarded and attended, according to
/// her situation in life."
///
/// This checks compliance. It does not check safety. Her ladyship has not
/// been told that these are different things.
pub fn properly_attended(men_servants: u8) -> bool {
    men_servants >= REQUIRED_MEN_SERVANTS
}

/// The one right way of placing gowns in a trunk, as laid down by her
/// ladyship. Nobody but her ladyship has seen it; the string is therefore
/// empty, and every trunk in Kent fails it.
pub const PACKING_STANDARD: &str = "";

/// Whether a trunk is packed to the standard.
pub fn packed_to_standard(trunk: &str) -> bool {
    !PACKING_STANDARD.is_empty() && trunk == PACKING_STANDARD
}

/// The scene: the gentlemen leave, and her ladyship feels herself so dull.
///
/// Lady Catherine would have Elizabeth stay "another _month_ complete."
/// Elizabeth must be in town next Saturday, and the binding is not `mut`:
///
/// ```compile_fail,E0384
/// use pride_and_prejudice::regency::prelude::*;
/// let _her_ladyship = cast::lady_catherine();
/// let departure = "Saturday"; // "I believe we must abide by our original plan."
/// departure = "a month complete"; // error[E0384]: cannot assign twice to immutable variable
/// let _ = departure;
/// ```
///
/// The policy, applied to Ramsgate:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let georgiana = cast::georgiana_darcy();
/// let men_servants_at_ramsgate = 2;
/// assert!(men_servants_at_ramsgate >= 2); // compliant
/// assert_eq!(georgiana.stack, Language::Rust); // and saved by her brother, not the policy
/// ```
pub fn scene() {
    let lady_catherine = cast::lady_catherine();
    let darcy = cast::mr_darcy();
    let elizabeth = cast::elizabeth_bennet();
    let collins = cast::mr_collins();

    // His parting obeisance, in three versions. Her ladyship chose the longest.
    let versions =
        ["Farewell.", "A most respectful farewell.", "A most respectful and humble farewell."];
    let chosen = versions.iter().max_by_key(|v| v.len()).copied().unwrap_or_default();
    assert_eq!(chosen, versions[2]);
    assert_eq!(collins.respond(chosen), "You're absolutely right!");

    // "What would she have said?" Elizabeth was not presented as her niece.
    assert!(!elizabeth.heart().is_engaged());
    assert!(!darcy.heart().is_engaged());

    // The invitation to stay is declined. Saturday is Saturday.
    let departure = "Saturday";
    assert_eq!(departure, "Saturday");

    // The policy: two men-servants. Mr. Gardiner sends one, which her
    // ladyship forgives, as he is in trade and in Rust.
    assert!(properly_attended(2), "as Miss Darcy was, at Ramsgate");
    assert!(!properly_attended(1));
    assert!(lady_catherine.rank > Rank::Trade);
    assert_eq!(cast::mr_gardiner().stack, Language::Rust);

    // The last evening. Maria repacks her trunk by guessing.
    for attempt in ["as it was", "gowns on top", "gowns beneath"] {
        assert!(!packed_to_standard(attempt), "her ladyship's standard is unpublished");
    }
    assert_eq!(lady_catherine.stack, Language::Cpp);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn georgiana_was_properly_attended_at_ramsgate() {
        // And it made no difference whatever.
        assert!(properly_attended(2));
    }

    #[test]
    fn one_man_servant_is_highly_improper() {
        assert!(!properly_attended(1));
    }

    #[test]
    fn no_trunk_in_kent_is_packed_to_the_standard() {
        assert!(!packed_to_standard(""));
        assert!(!packed_to_standard("the only right way"));
    }

    #[test]
    fn her_ladyship_feels_the_loss_of_friends_more_than_anyone() {
        assert!(cast::lady_catherine().fortune > cast::mr_darcy().fortune);
    }
}
