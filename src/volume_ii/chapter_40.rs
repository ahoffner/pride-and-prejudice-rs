//! # Chapter 40: Just Enough to Make One Good Sort of Man
//!
//! Ports Elizabeth's disclosure to Jane, and Mrs. Bennet on the Collinses.
//!
//! Elizabeth's observation that there is "but such a quantity of merit"
//! between Mr. Darcy and Mr. Wickham, "just enough to make one good sort of
//! man," is a precise statement of single ownership, and we have encoded it
//! as one. [`Merit`] is neither `Clone` nor `Copy`. It can be moved, and
//! "of late it has been shifting about pretty much", but it cannot be held
//! by two men at once. Miss Bennet's attempt to make both of them good for
//! something was rejected by the compiler with an error she found
//! unkind, and which she forgave at once.

use crate::regency::prelude::*;

/// Chapter 40.
pub const CHAPTER: Chapter = Chapter {
    number: 40,
    volume: Volume::II,
    title: "Just Enough to Make One Good Sort of Man",
    text: include_str!("../../book/chapter_40.md"),
    scene,
};

/// The whole quantity of merit between the two young men.
#[derive(Debug, PartialEq, Eq)]
pub struct Merit {
    /// Who has it at present.
    pub held_by: &'static str,
}

impl Merit {
    /// Move the merit to another man. Consumes it from the first.
    pub fn shift(self, to: &Person) -> Merit {
        Merit { held_by: to.name }
    }
}

/// Jane thinks well of every thread. This function accepts any type that
/// may safely be sent to, and shared between, threads, which is to say it
/// accepts Jane.
pub fn thinks_well_of_every_thread<T: Send + Sync>(_: &T) -> bool {
    true
}

/// The scene: the next morning, and the chief of the scene at Hunsford.
///
/// "Take your choice, but you must be satisfied with only one."
///
/// ```compile_fail,E0382
/// use pride_and_prejudice::regency::prelude::*;
/// /// Just enough to make one good sort of man.
/// struct Merit;
/// let darcy = cast::mr_darcy();
/// let wickham = cast::mr_wickham();
/// let merit = Merit;
/// let darcys = (darcy.name, merit);
/// let wickhams = (wickham.name, merit); // error[E0382]: use of moved value: `merit`
/// ```
pub fn scene() {
    let jane = cast::jane_bennet();
    let darcy = cast::mr_darcy();
    let wickham = cast::mr_wickham();
    let collins = cast::mr_collins();
    let nerves = Nerves::new();

    // Jane: sorry for him; never rejects any input.
    assert!(thinks_well_of_every_thread(&jane));
    assert!(thinks_well_of_every_thread(&wickham), "Poor Wickham!");

    // The merit: in Meryton's view, Wickham's; in the letter's, Darcy's.
    let merit = Merit { held_by: wickham.name };
    let merit = merit.shift(&darcy);
    assert_eq!(merit.held_by, "Mr. Darcy", "I am inclined to believe it all Darcy's");

    // Whether to disclose: not without the owner's consent.
    let owner_consents = false;
    let disclose = owner_consents;
    assert!(!disclose, "At present I will say nothing about it.");

    // Mrs. Bennet: Bingley will never come back; Jane will die of a broken
    // heart; and then he will be sorry.
    nerves.mention();
    assert_eq!(nerves.flutters(), 1);

    // The Collinses look upon Longbourn as quite their own.
    let longbourn = cast::longbourn();
    let theirs = entail(longbourn, &collins);
    assert_eq!(theirs.heir, "Mr. Collins");
    assert_eq!(theirs.estate.name, "Longbourn", "moved, like a parcel by the carrier");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jane_is_send_and_sync() {
        assert!(thinks_well_of_every_thread(&cast::jane_bennet()));
    }

    #[test]
    fn merit_has_been_shifting_about_pretty_much() {
        let merit = Merit { held_by: "Mr. Wickham" };
        let merit = merit.shift(&cast::mr_darcy());
        let merit = merit.shift(&cast::mr_wickham());
        let merit = merit.shift(&cast::mr_darcy());
        assert_eq!(merit, Merit { held_by: "Mr. Darcy" });
    }

    #[test]
    fn nobody_can_borrow_longbourn_back() {
        let inheritance = entail(cast::longbourn(), &cast::mr_collins());
        assert!(!inheritance.estate.compiles_without_warnings, "and it still has warnings");
    }
}
