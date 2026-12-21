//! # Chapter 46: A Reference With No Lifetime
//!
//! Ports Jane's two letters and Elizabeth's interview with Mr. Darcy.
//!
//! Incident report, Lambton, morning of the third day. Lydia Bennet has
//! left Brighton with Mr. Wickham. No owner has been established for her
//! and no lifetime can be named, so the compiler will not let any function
//! hand her back (see [`whereabouts`]). Her route was traced from
//! Brighton to Clapham and then lost. We model what is known, and
//! decline to model what is not.
//!
//! The decision to keep the Ramsgate postmortem under embargo (Chapter 45)
//! is reviewed here and found to have been mistaken. Elizabeth has asked
//! that this be recorded. It is recorded.

use crate::regency::prelude::*;

/// Chapter 46.
pub const CHAPTER: Chapter = Chapter {
    number: 46,
    volume: Volume::III,
    title: "A Reference With No Lifetime",
    text: include_str!("../../book/chapter_46.md"),
    scene,
};

/// Jane's first letter, the latter half. (The direction was written ill.)
pub const FIRST: Letter = Letter::new(
    "Jane Bennet",
    "Elizabeth Bennet",
    "She is gone off to Scotland with one of his officers; to own the truth, with Wickham!",
);

/// Jane's second letter.
pub const SECOND: Letter = Letter::new(
    "Jane Bennet",
    "Elizabeth Bennet",
    "There is but too much reason to fear they are not gone to Scotland.",
);

/// Where the fugitives were last seen, in order. After the last stage,
/// nothing.
pub const ROUTE: [&str; 4] = ["Brighton", "Epsom", "Clapham", "the London road"];

/// Where Lydia is.
///
/// The question cannot be answered with a reference, because nobody owns
/// her. Elizabeth first tried to write it so, and it would not compile;
/// there is no lifetime to give the answer:
///
/// ```compile_fail,E0106
/// use pride_and_prejudice::regency::prelude::*;
/// fn gone_off_with_wickham() -> &Person { // error[E0106]: missing lifetime specifier
///     unimplemented!("they removed into a hackney coach")
/// }
/// ```
///
/// Mr. Wickham's own version, which takes an officer and returns a wife,
/// fares no better. The girl he returns does not outlive the journey:
///
/// ```compile_fail,E0515
/// use pride_and_prejudice::regency::prelude::*;
/// fn elope(_officer: &Person) -> &Person {
///     let lydia = cast::lydia_bennet();
///     &lydia // error[E0515]: cannot return reference to local variable `lydia`
/// }
/// ```
///
/// So the honest signature is the only one that compiles; and its honest
/// answer, as of this chapter, is `None`:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// fn where_is_she() -> Option<&'static Person> { None }
/// assert!(where_is_she().is_none());
/// ```
pub fn whereabouts(traced_to: usize) -> Option<&'static str> {
    ROUTE.get(traced_to).copied()
}

/// Jane's opinion of anyone. Requires `Send + Sync`: she will share it
/// with every thread, and expects every thread to deserve it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JanesOpinion {
    /// Of whom.
    pub of: &'static str,
    /// What she hopes.
    pub hopes: &'static str,
}

/// Forms Jane's opinion. It is the same opinion she forms of everybody.
pub fn jane_thinks_of(person: &Person) -> JanesOpinion {
    JanesOpinion { of: person.name, hopes: "that his character has been misunderstood" }
}

/// Compile-time proof that Jane's opinion can be sent anywhere.
const fn assert_send_sync<T: Send + Sync>() {}
const _: () = assert_send_sync::<JanesOpinion>();

/// The scene: two letters, an interview, and a carriage on the road to
/// Longbourn.
pub fn scene() {
    let elizabeth = cast::elizabeth_bennet();
    let darcy = cast::mr_darcy();
    let wickham = cast::mr_wickham();
    let lydia = cast::lydia_bennet();
    let kitty = cast::kitty_bennet();

    // The letters are read; and read again.
    for _ in 0..2 {
        assert!(FIRST.read().contains("Wickham"));
        assert!(SECOND.read().contains("not gone to Scotland"));
    }
    assert_eq!(FIRST.to, elizabeth.name);

    // Traced as far as the London road, and no further.
    assert_eq!(whereabouts(2), Some("Clapham"));
    assert_eq!(whereabouts(ROUTE.len()), None);

    // No engagement; no marriage; no owner.
    assert!(!lydia.heart().is_engaged());
    assert!(!wickham.heart().is_engaged());
    assert!(!wickham.fortune.is_large(), "she has no money, nothing that can tempt him");

    // Jane cannot think so ill of him.
    assert_eq!(jane_thinks_of(&wickham).hopes, jane_thinks_of(&darcy).hopes);

    // Kitty depends on Lydia transitively, and breaks with her.
    assert_eq!(kitty.stack, lydia.stack);

    // He readily assures her of his secrecy, and goes away gravely.
    let regard = Pride::of(&darcy);
    assert!(regard.still_held(), "it is not his pride she sees him leave with");
    regard.humble();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_are_certainly_not_gone_to_scotland() {
        assert!(!ROUTE.contains(&"Gretna Green"));
    }

    #[test]
    fn nothing_was_seen_after_clapham_but_the_london_road() {
        assert_eq!(ROUTE.last(), Some(&"the London road"));
        assert!(whereabouts(4).is_none());
    }

    #[test]
    fn jane_hopes_the_best_of_everybody() {
        let everybody = [cast::mr_wickham(), cast::mr_darcy(), cast::caroline_bingley()];
        assert!(everybody.iter().all(|p| jane_thinks_of(p).hopes.contains("misunderstood")));
    }
}
