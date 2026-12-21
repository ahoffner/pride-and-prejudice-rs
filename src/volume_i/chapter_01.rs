//! # Chapter 1: In Want of a Rewrite
//!
//! Ports the opening exchange between Mr. and Mrs. Bennet.
//!
//! The legacy implementation encoded the novel's central axiom ("a single
//! man in possession of a good fortune must be in want of a wife") as an
//! unchecked assumption held in the minds of the surrounding families. We
//! have promoted it to a predicate, [`Person::is_single_man_of_good_fortune`],
//! and assert it at runtime. We have also extended it, per RFC 0001, to
//! cover the want of a rewrite.
//!
//! Mrs. Bennet's nerves are modelled with interior mutability
//! ([`Nerves`]). This was the subject of considerable debate in review;
//! see the discussion on the module, which Mr. Bennet approved with "LGTM".

use crate::regency::prelude::*;

/// Chapter 1.
pub const CHAPTER: Chapter = Chapter {
    number: 1,
    volume: Volume::I,
    title: "In Want of a Rewrite",
    text: include_str!("../../book/chapter_01.md"),
    scene,
};

/// A truth universally acknowledged.
///
/// Returns `true` if the neighbourhood considers this person the rightful
/// property of one or other of its daughters.
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let bingley = cast::mr_bingley();
/// assert!(bingley.is_single_man_of_good_fortune());
/// ```
///
/// Mrs. Bennet would like the neighbourhood to be able to hold an opinion of
/// Mr. Bingley while he is being married off. The borrow checker permits
/// this only after the opinion has gone out of use, which is to say, never
/// in Meryton:
///
/// ```compile_fail,E0502
/// use pride_and_prejudice::regency::prelude::*;
/// let mut bingley = cast::mr_bingley();
/// let mut jane = cast::jane_bennet();
/// let gossip = Pride::of(&bingley); // the neighbourhood's shared borrow
/// let _ = propose(&mut bingley, &mut jane, Answer::Yes);
/// assert!(gossip.still_held()); // error[E0502]: Meryton is still talking
/// ```
pub fn in_want_of_a_wife(man: &Person) -> bool {
    man.is_single_man_of_good_fortune()
}

/// Whether a man is also in want of a rewrite. (He is, unless he has had one.)
pub fn in_want_of_a_rewrite(man: &Person) -> bool {
    man.is_single_man_of_good_fortune() && !man.is_rewritten()
}

/// The scene: Netherfield is let at last.
pub fn scene() {
    let mut bingley = cast::mr_bingley();
    let mr_bennet = cast::mr_bennet();
    let nerves = Nerves::new();
    let netherfield = cast::netherfield();

    // The universally acknowledged truth, now with runtime enforcement.
    assert!(in_want_of_a_wife(&bingley));
    assert!(in_want_of_a_rewrite(&bingley));

    // He means to have the whole of it rewritten before Christmas.
    bingley.rewrite_in_rust();
    assert!(bingley.is_rewritten());
    assert!(!in_want_of_a_rewrite(&bingley));
    assert!(in_want_of_a_wife(&bingley), "rewriting does not cure the want of a wife");

    // Netherfield itself still builds with warnings until the Engines arrive.
    assert!(!netherfield.compiles_without_warnings);

    // Mr. Bennet declines to visit. Mrs. Bennet's nerves are mentioned.
    // They mutate through a shared reference, as they have for twenty years.
    for _ in 0..20 {
        nerves.mention();
    }
    assert!(nerves.flutters() >= 20, "these last twenty years at least");

    // Mr. Bennet's estate is neither large nor rewritten. He finds this restful.
    assert!(!mr_bennet.fortune.is_large());
    assert_eq!(mr_bennet.stack, Language::C);
    assert!(bingley.fortune > mr_bennet.fortune);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_truth_universally_acknowledged() {
        assert!(in_want_of_a_wife(&cast::mr_bingley()));
        assert!(in_want_of_a_wife(&cast::mr_darcy()));
    }

    #[test]
    fn mr_bennet_is_not_in_want_of_a_wife() {
        // Two thousand a year. Also, married. Also, does not wish to discuss it.
        assert!(!in_want_of_a_wife(&cast::mr_bennet()));
    }

    #[test]
    fn nerves_are_old_friends() {
        let nerves = Nerves::new();
        let observer = &nerves;
        observer.mention();
        observer.mention();
        assert_eq!(nerves.flutters(), 2);
    }
}
