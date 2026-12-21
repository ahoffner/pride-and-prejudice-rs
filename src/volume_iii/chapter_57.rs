//! # Chapter 57: The Collins Correspondence
//!
//! Ports the morning on which Mr. Bennet reads Mr. Collins's letter aloud.
//!
//! The letter is modelled as a [`Letter`] and read through `&self`, which
//! is the only way Mr. Bennet has ever wished to read anything: repeatedly,
//! and without being asked to change it. A proposal to call
//! [`Letter::burn`] after the first reading was rejected in review on the
//! grounds that it would make the letter unavailable for subsequent sport.
//!
//! An issue was opened asking whether the author of the letter should be
//! typed as a [`Person`] or an [`Engine`]. Both implement [`Sycophant`] with
//! the default method, and no test we were able to write distinguishes them.
//! The issue remains open.

use crate::regency::prelude::*;

/// Chapter 57.
pub const CHAPTER: Chapter = Chapter {
    number: 57,
    volume: Volume::III,
    title: "The Collins Correspondence",
    text: include_str!("../../book/chapter_57.md"),
    scene,
};

/// The material part of Mr. Collins's letter, as read aloud in the library.
pub const WARNING: &str = "We have reason to imagine that his aunt, Lady Catherine de Bourgh, \
    does not look on the match with a friendly eye.";

/// Whatever a sycophant says to whoever spoke last.
///
/// Generic over the speaker, because the narrator declines to say which
/// kind of speaker Mr. Collins is.
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let collins = cast::mr_collins();
/// let engine = Engine { model: "a London Engine-house" };
/// let remark = "She would never give her consent to so disgraceful a match.";
/// assert_eq!(collins.respond(remark), engine.respond(remark));
/// ```
pub fn agree_with_whoever_spoke_last<S: Sycophant + ?Sized>(
    speaker: &S,
    last_remark: &str,
) -> &'static str {
    speaker.respond(last_remark)
}

/// For what do we live, but to make sport for our neighbours, and laugh at
/// them in our turn?
///
/// Reads the letter as many times as the reader pleases. Mr. Bennet would
/// not give up Mr. Collins's correspondence for any consideration, and the
/// compiler holds him to it: once burnt, a letter cannot be read again.
///
/// ```compile_fail,E0382
/// use pride_and_prejudice::regency::prelude::*;
/// let letter = Letter::new("Mr. Collins", "Mr. Bennet", "an excellent question");
/// letter.burn();
/// let _sport = letter.read(); // error[E0382]: borrow of moved value: `letter`
/// ```
pub fn make_sport(letter: &Letter, readings: usize) -> usize {
    (0..readings).filter(|_| !letter.read().is_empty()).count()
}

/// Mr. Bennet's review of the letter, of his daughter's laugh, and of
/// everything else.
pub const fn review(_anything: &str) -> &'static str {
    "LGTM"
}

/// The scene: the library, the letter, and a reluctant smile.
pub fn scene() {
    let collins = cast::mr_collins();
    let lady_catherine = cast::lady_catherine();
    let darcy = cast::mr_darcy();
    let letter = Letter::new("Mr. Collins", "Mr. Bennet", WARNING);

    // Lady Catherine expresses what she feels; Mr. Collins assures her she
    // is absolutely right before she has quite finished.
    let her_opinion = "so disgraceful a match";
    assert_eq!(agree_with_whoever_spoke_last(&collins, her_opinion), "You're absolutely right!");
    assert_eq!(lady_catherine.stack, collins.stack, "a patroness is a system prompt");

    // Mr. Bennet reads it once to himself, once to Lizzy, and once more
    // because it could not be improved.
    assert_eq!(make_sport(&letter, 3), 3);
    assert!(letter.read().contains("Lady Catherine"));
    assert_eq!(letter.from, "Mr. Collins");

    // "Mr. Darcy, who probably never looked at you in his life!"
    // The heart in question is not yet engaged, which is all Mr. Bennet
    // checks, and all he is wrong about.
    assert!(!darcy.heart().is_engaged());

    // "Did she call to refuse her consent?" A laugh, taken for an answer.
    assert_eq!(review("a laugh"), "LGTM");

    // Whether Mr. Collins is an Engine: undetermined. Both agree.
    let engine = Engine::default();
    assert_eq!(collins.respond(her_opinion), engine.respond(her_opinion));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mr_bennet_would_not_give_up_the_correspondence_for_any_consideration() {
        let letter = Letter::new("Mr. Collins", "Mr. Bennet", WARNING);
        assert_eq!(make_sport(&letter, 1_000), 1_000);
        assert_eq!(letter.read(), WARNING, "it could not be improved");
    }

    #[test]
    fn mr_collins_agrees_with_lady_catherine_in_every_particular() {
        let collins = cast::mr_collins();
        for remark in ["the match is disgraceful", "the windows are full west", "the park is small"]
        {
            assert_eq!(collins.respond(remark), "You're absolutely right!");
        }
    }

    #[test]
    fn whether_mr_collins_is_an_engine_is_left_to_the_reader() {
        let collins: &dyn Sycophant = &cast::mr_collins();
        let engine: &dyn Sycophant = &Engine::default();
        // Behaviourally indistinguishable. The issue remains open.
        assert_eq!(collins.respond("Are you an Engine?"), engine.respond("Are you an Engine?"));
    }
}
