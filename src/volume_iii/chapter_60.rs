//! # Chapter 60: On the Liveliness of Your Mind
//!
//! Ports Elizabeth's inquiry into how Mr. Darcy could ever have begun, the
//! letters to the Gardiners, to Lady Catherine and to Mr. Collins, and the
//! Collinses' removal to Lucas Lodge.
//!
//! Every [`Person`] in the prelude implements [`Sycophant`] through the
//! default method, as does every [`Engine`]. Elizabeth's [`Impertinence`] is
//! the only implementation in the codebase that overrides it. Reviewers
//! asked whether a type that tells its caller he is wrong could be
//! considered a regression. Mr. Darcy marked the review resolved without
//! comment, which is understood to mean that he fell in love with it.

use crate::regency::prelude::*;

/// Chapter 60.
pub const CHAPTER: Chapter = Chapter {
    number: 60,
    volume: Volume::III,
    title: "On the Liveliness of Your Mind",
    text: include_str!("../../book/chapter_60.md"),
    scene,
};

/// The liveliness of Elizabeth's mind. "You may as well call it
/// impertinence at once. It was very little less."
///
/// A sycophant that is not one: the sole override of
/// [`Sycophant::respond`] in the novel.
#[derive(Debug)]
pub struct Impertinence<'a> {
    /// Whose mind is lively.
    pub of: &'a Person,
}

impl Sycophant for Impertinence<'_> {
    fn respond(&self, remark: &str) -> &'static str {
        if remark.is_empty() {
            "You might have talked to me more when you came to dinner."
        } else {
            "You are wrong, Mr. Darcy."
        }
    }
}

/// The hour, the spot, the look, or the words, which laid the foundation.
///
/// "I was in the middle before I knew that I had begun."
pub const fn when_he_began() -> Option<&'static str> {
    None
}

/// Every woman and every Engine in London, consulted on the same remark.
///
/// They are, as Elizabeth observes, so very much alike that one cannot tell
/// them apart by what they say:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let miss_bingley = cast::caroline_bingley();
/// let engine = Engine { model: "the newest from London" };
/// let remark = "How delighted Miss Darcy will be to receive such a letter!";
/// assert_eq!(miss_bingley.respond(remark), "You're absolutely right!");
/// assert_eq!(engine.respond(remark), miss_bingley.respond(remark));
/// ```
pub fn officious_attention(remark: &str, admirers: &[&dyn Sycophant]) -> usize {
    admirers.iter().filter(|a| a.respond(remark) == "You're absolutely right!").count()
}

/// The scene: an account of a beginning, and the letters that follow it.
pub fn scene() {
    let darcy = cast::mr_darcy();
    let elizabeth = cast::elizabeth_bennet();
    let caroline = cast::caroline_bingley();
    let collins = cast::mr_collins();
    let engine = Engine { model: "London" };

    // "How could you begin?"
    assert_eq!(when_he_began(), None, "it is too long ago");

    // "You were sick of civility, of deference, of officious attention."
    let remark = "Mr. Darcy writes uncommonly fast.";
    let deference = officious_attention(remark, &[&caroline, &engine, &collins]);
    assert_eq!(deference, 3);

    // "Now be sincere; did you admire me for my impertinence?"
    let lizzy = Impertinence { of: &elizabeth };
    assert_ne!(lizzy.respond(remark), "You're absolutely right!");
    assert_eq!(officious_attention(remark, &[&lizzy]), 0, "I roused, and interested you");
    assert_eq!(lizzy.of.name, "Elizabeth Bennet");

    // Letters. Mr. Darcy's to Lady Catherine is "in a different style".
    let to_mrs_gardiner =
        Letter::new(elizabeth.name, "Mrs. Gardiner", "I am the happiest creature in the world.");
    let to_lady_catherine =
        Letter::new(darcy.name, "Lady Catherine de Bourgh", "(in a different style)");
    let to_mr_collins = Letter::new(
        "Mr. Bennet",
        collins.name,
        "If I were you, I would stand by the nephew. He has more to give.",
    );
    assert!(to_mrs_gardiner.read().contains("happiest"));
    assert_ne!(to_lady_catherine.read(), to_mrs_gardiner.read());

    // Mr. Bennet has spoken last. Mr. Collins agrees.
    assert_eq!(collins.respond(to_mr_collins.read()), "You're absolutely right!");

    // Sir William's benchmark is wrong by some minutes. Mr. Darcy bears it
    // with very decent composure, and does not file an issue.
    let pemberley = cast::pemberley();
    assert!(pemberley.compiles_without_warnings);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn he_was_in_the_middle_before_he_knew_that_he_had_begun() {
        assert!(when_he_began().is_none());
    }

    #[test]
    fn she_is_the_only_one_who_ever_told_him_he_was_wrong() {
        let elizabeth = cast::elizabeth_bennet();
        let caroline = cast::caroline_bingley();
        let engine = Engine::default();
        let lizzy = Impertinence { of: &elizabeth };
        let everyone: [&dyn Sycophant; 3] = [&caroline, &engine, &lizzy];
        assert_eq!(officious_attention("I am right", &everyone), 2);
    }

    #[test]
    fn a_man_who_had_felt_less_might() {
        let elizabeth = cast::elizabeth_bennet();
        let lizzy = Impertinence { of: &elizabeth };
        assert_eq!(lizzy.respond(""), "You might have talked to me more when you came to dinner.");
    }
}
