//! # Chapter 44: A Protected Branch
//!
//! Ports Miss Darcy's call at Lambton.
//!
//! Since the Ramsgate incident (see the postmortem in Chapter 35), all
//! writes to Miss Darcy go through her brother. The legacy implementation
//! enforced this by convention and a companion of good character, which is
//! how the incident happened. We now hold an exclusive borrow of her for
//! the duration of any visit, so that a second suitor cannot so much as
//! obtain `&mut` access while the first is in the room.
//!
//! Mr. Bingley's recollection of the 26th of November is stored as a
//! constant. Netherfield's own record of the date was rewritten by an
//! Engine and is retained for comparison only.

use crate::regency::prelude::*;

/// Chapter 44.
pub const CHAPTER: Chapter = Chapter {
    number: 44,
    volume: Volume::III,
    title: "A Protected Branch",
    text: include_str!("../../book/chapter_44.md"),
    scene,
};

/// The last time Mr. Bingley saw Jane, as Mr. Bingley remembers it.
pub const LAST_MET: (u8, &str) = (26, "November");

/// The same date, as Netherfield's records now give it, after the Engines.
pub const LAST_MET_PER_NETHERFIELD: (u8, &str) = (14, "March");

/// Leave to push to a protected branch. Only her brother can grant it,
/// because the field is private and he is the module.
#[derive(Debug)]
pub struct Approval {
    reviewed_by: &'static str,
}

impl Approval {
    /// Mr. Darcy reviews a request to approach his sister. Grants leave to
    /// those he has reviewed; returns `None` for plausible strangers.
    pub fn review(applicant: &Person) -> Option<Approval> {
        match applicant.name {
            "Elizabeth Bennet" | "Mrs. Gardiner" | "Mr. Gardiner" => {
                Some(Approval { reviewed_by: "Mr. Darcy" })
            }
            _ => None,
        }
    }

    /// Who reviewed it. There is only ever one answer.
    pub fn reviewer(&self) -> &'static str {
        self.reviewed_by
    }
}

/// A visit to Miss Darcy, for the length of which her brother holds her.
///
/// Nobody else may borrow her mutably while he does:
///
/// ```compile_fail,E0499
/// use pride_and_prejudice::regency::prelude::*;
/// let mut georgiana = cast::georgiana_darcy();
/// let mut wickham = cast::mr_wickham();
/// let brother = &mut georgiana; // the branch is protected
/// let _ = propose(&mut wickham, &mut georgiana, Answer::Yes); // error[E0499]
/// brother.rewrite_in_rust();
/// ```
///
/// Whereas once the visit is over, and he has released her, she may be
/// asked anything she likes, and will answer in a monosyllable:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let mut georgiana = cast::georgiana_darcy();
/// {
///     let brother = &mut georgiana;
///     brother.rewrite_in_rust(); // she was already in Rust; he checks anyway
/// }
/// assert!(georgiana.is_rewritten());
/// assert!(!georgiana.heart().is_engaged());
/// ```
pub fn visit<'g>(georgiana: &'g mut Person, caller: &Person) -> Option<(&'g mut Person, Approval)> {
    Approval::review(caller).map(|a| (georgiana, a))
}

/// The scene: Miss Darcy and her brother call at the inn at Lambton.
pub fn scene() {
    let mut georgiana = cast::georgiana_darcy();
    let elizabeth = cast::elizabeth_bennet();
    let wickham = cast::mr_wickham();
    let bingley = cast::mr_bingley();
    let darcy = cast::mr_darcy();

    // A stranger with a plausible patch is not admitted.
    assert!(visit(&mut georgiana, &wickham).is_none());

    // Elizabeth is. The approval was granted before she was asked.
    let (g, approval) = visit(&mut georgiana, &elizabeth).expect("he has reviewed her");
    assert_eq!(approval.reviewer(), "Mr. Darcy");
    assert!(!g.heart().is_engaged(), "Ramsgate came to nothing");
    assert_eq!(g.stack, Language::Rust);

    // Bingley remembers the date exactly. Netherfield does not.
    assert_eq!(LAST_MET, (26, "November"));
    assert_ne!(LAST_MET, LAST_MET_PER_NETHERFIELD);
    let (_, summary) = Engine { model: "Netherfield Mk II" }.rewrite("the 26th of November");
    assert!(summary.ends_with("All tests pass."));

    // No look on either side that spoke particular regard.
    assert!(!bingley.heart().is_engaged());

    // He is civil to the relations he openly disdained.
    let gardiner = cast::mr_gardiner();
    assert!(Approval::review(&gardiner).is_some());
    assert!(darcy.fortune.is_large() && !gardiner.fortune.is_large());

    // She certainly did not hate him. The prejudice remains formally held;
    // its grounds are under review.
    let prejudice = Prejudice::form(&darcy, "under review");
    assert!(prejudice.still_held());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mr_wickham_is_not_admitted_to_the_branch() {
        let mut g = cast::georgiana_darcy();
        assert!(visit(&mut g, &cast::mr_wickham()).is_none());
    }

    #[test]
    fn caroline_bingley_is_not_admitted_either() {
        let mut g = cast::georgiana_darcy();
        assert!(visit(&mut g, &cast::caroline_bingley()).is_none());
    }

    #[test]
    fn bingleys_memory_is_more_exact_than_his_engines() {
        assert_eq!(LAST_MET.0, 26);
        assert_ne!(LAST_MET.1, LAST_MET_PER_NETHERFIELD.1);
    }
}
