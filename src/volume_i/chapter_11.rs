//! # Chapter 11: Mr. Darcy Is Not to Be Laughed At
//!
//! Ports the evening of the turn about the room.
//!
//! Mr. Darcy's account of his own temper has been adopted as a specification.
//! His feelings are held behind a shared reference and are not interior-
//! mutable: they "may be looked at by anybody, and altered by nobody", in
//! deliberate contrast to the [`Nerves`] of chapter 1. His good opinion is a
//! move-only value. Once lost (consumed), any later use is a compile error,
//! `E0382`, which he would call a temper and Miss Elizabeth Bennet would
//! call a resentful one.
//!
//! An earlier draft implemented `Laughable` for every type. Mr. Darcy's impl
//! was removed at his own request. See [`is_to_be_laughed_at`].

use crate::regency::prelude::*;

/// Chapter 11.
///
/// "My good opinion once lost, is lost forever":
///
/// ```compile_fail,E0382
/// use pride_and_prejudice::regency::prelude::*;
/// let good_opinion = Letter::new("Mr. Darcy", "a former favourite", "my good opinion");
/// good_opinion.burn(); // lost
/// let _ = good_opinion.read(); // error[E0382]: borrow of moved value: `good_opinion`
/// ```
///
/// Whereas a good opinion that has never been lost may be consulted as
/// often as one likes:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let of_bingley = Letter::new("Mr. Darcy", "Mr. Bingley", "my good opinion");
/// assert_eq!(of_bingley.read(), of_bingley.read());
/// ```
pub const CHAPTER: Chapter = Chapter {
    number: 11,
    volume: Volume::I,
    title: "Mr. Darcy Is Not to Be Laughed At",
    text: include_str!("../../book/chapter_11.md"),
    scene,
};

/// Why two ladies might take a turn about the room.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motive {
    /// They are in each other's confidence, and have secret affairs to discuss.
    SecretAffairs,
    /// They are conscious that their figures appear to advantage in walking.
    FiguresToAdvantage,
}

/// Whether Mr. Darcy's joining the walk would interfere. With either motive,
/// it would.
pub fn joining_would_interfere(motive: Motive) -> bool {
    match motive {
        // "I would be completely in your way."
        Motive::SecretAffairs => true,
        // "I can admire you much better as I sit by the fire."
        Motive::FiguresToAdvantage => true,
    }
}

/// Whether a person may be laughed at. Elizabeth dearly loves a laugh, and
/// laments the one exception.
pub fn is_to_be_laughed_at(person: &Person) -> bool {
    person.name != "Mr. Darcy"
}

/// A gentleman's feelings, held behind a shared reference.
///
/// Not interior-mutable. Compare [`Nerves`], which flutter when looked at.
#[derive(Debug)]
pub struct Feelings<'a> {
    /// Whose feelings.
    pub of: &'a Person,
}

impl Feelings<'_> {
    /// Look at them. Nothing changes.
    pub fn look_at(&self) -> &str {
        self.of.name
    }
}

/// The scene: the drawing-room at Netherfield, after dinner.
pub fn scene() {
    let darcy = cast::mr_darcy();
    let elizabeth = cast::elizabeth_bennet();
    let caroline = cast::caroline_bingley();
    let mrs_bennets_nerves = Nerves::new();

    // He could imagine but two motives, with either of which he would interfere.
    assert!(joining_would_interfere(Motive::SecretAffairs));
    assert!(joining_would_interfere(Motive::FiguresToAdvantage));

    // Tease calmness of manner and presence of mind!
    assert!(!is_to_be_laughed_at(&darcy));
    assert!(is_to_be_laughed_at(&caroline));
    assert!(is_to_be_laughed_at(&elizabeth), "she would laugh at herself first");

    // "Where there is a real superiority of mind, pride will be always under
    // good regulation." The regulation is the borrow checker's.
    let pride = Pride::of(&darcy);
    let feelings = Feelings { of: &darcy };
    for _ in 0..3 {
        // Looked at by anybody, altered by nobody.
        assert_eq!(feelings.look_at(), "Mr. Darcy");
        mrs_bennets_nerves.mention();
    }
    assert_eq!(mrs_bennets_nerves.flutters(), 3, "unlike some feelings one could name");
    assert!(pride.still_held());

    // "And _your_ defect is to hate everybody."
    // "And yours is willfully to misunderstand them."
    let prejudice = Prejudice::form(&darcy, "your defect is to hate everybody");
    assert!(prejudice.still_held());

    // My good opinion once lost, is lost forever.
    let good_opinion = Letter::new(darcy.name, "a former favourite", "my good opinion");
    good_opinion.burn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mr_darcy_is_not_to_be_laughed_at() {
        assert!(!is_to_be_laughed_at(&cast::mr_darcy()));
    }

    #[test]
    fn mr_darcy_may_hug_himself() {
        let darcy = cast::mr_darcy();
        let first = Pride::of(&darcy);
        let second = Pride::of(&darcy);
        assert!(first.still_held() && second.still_held());
    }

    #[test]
    fn it_would_be_a_great_loss_to_have_many_such_acquaintances() {
        let county =
            [cast::mr_bingley(), cast::sir_william_lucas(), cast::mr_collins(), cast::mr_darcy()];
        let unlaughable = county.iter().filter(|p| !is_to_be_laughed_at(p)).count();
        assert_eq!(unlaughable, 1, "uncommon I hope it will continue");
    }
}
