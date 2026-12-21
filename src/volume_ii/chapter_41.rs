//! # Chapter 41: Looks Good to Me
//!
//! Ports the regiment's departure, Mrs. Forster's invitation, Elizabeth's
//! private remonstrance with her father, and her last evening with Mr.
//! Wickham.
//!
//! Elizabeth's objection to the Brighton scheme is the most thorough review
//! filed in Volume II: it identifies the risk, names the affected parties,
//! notes that Miss Catherine is a transitive dependency, and predicts the
//! failure. Mr. Bennet's response was longer than any he has given before,
//! and has been ported in full by [`mr_bennets_review`]. The change was
//! merged. It went out on a Friday.

use crate::regency::prelude::*;

/// Chapter 41.
pub const CHAPTER: Chapter = Chapter {
    number: 41,
    volume: Volume::II,
    title: "Looks Good to Me",
    text: include_str!("../../book/chapter_41.md"),
    scene,
};

/// Days of the week, for the purpose of knowing when Lydia will go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Day {
    /// A day on which nothing is deployed.
    Thursday,
    /// The only day Lydia has ever deployed anything.
    Friday,
}

/// Elizabeth's objections, in the order she represented them to her father.
pub const OBJECTIONS: [&str; 5] = [
    "the improprieties of Lydia's general behaviour",
    "the little advantage of the friendship of such a woman as Mrs. Forster",
    "the temptations of Brighton, which must be greater than at home",
    "she has never read a warning in her life",
    "in this danger Kitty also is comprehended",
];

/// Mr. Bennet's review of any change whatever, after due consideration.
///
/// The prose of Chapter 41 is the longest form of this review on record.
/// "Do not make yourself uneasy, my love… Let her go, then." When all its
/// kindness and all its wit are taken away, this is what remains.
pub fn mr_bennets_review(_objections: &[&str]) -> &'static str {
    "LGTM"
}

/// Whether Kitty breaks. She breaks whenever Lydia does, and when Lydia goes
/// to Brighton without her.
pub fn kitty_weeps(lydia_away: bool, kitty_invited: bool) -> bool {
    lydia_away && !kitty_invited
}

/// The scene: the last week of the regiment's stay in Meryton.
///
/// "She is luckily too poor to be an object of prey to anybody":
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let lydia = cast::lydia_bennet();
/// let wickham = cast::mr_wickham();
/// assert_eq!(lydia.fortune, Fortune::per_annum(0)); // nothing worth the taking
/// assert_eq!(wickham.fortune, Fortune::per_annum(0)); // and nothing to lose
/// assert_eq!(wickham.stack, Language::C); // never audited
/// ```
pub fn scene() {
    let mr_bennet = cast::mr_bennet();
    let darcy = cast::mr_darcy();
    let wickham = cast::mr_wickham();
    let nerves = Nerves::new();

    // "If one could but go to Brighton!" A little sea-bathing.
    nerves.mention();
    nerves.mention();
    assert!(nerves.flutters() >= 2);

    // Mrs. Forster's invitation is to Lydia only.
    assert!(kitty_weeps(true, false), "I am two years older");

    // Elizabeth's remonstrance, and her father's answer.
    let review = mr_bennets_review(&OBJECTIONS);
    assert_eq!(OBJECTIONS.len(), 5);
    assert_eq!(review, "LGTM");
    assert!(!mr_bennet.fortune.is_large(), "too poor to be an object of prey");

    // "Mr. Darcy improves upon acquaintance." He has not changed; her
    // understanding of him has. `darcy` is not `mut`, and was never asked to be.
    let mut understood = 0_u32;
    for _ in 0..3 {
        understood += 1;
    }
    assert_eq!(darcy.stack, Language::Rust);
    assert_eq!(understood, 3);

    // Wickham: a sameness to disgust and weary.
    let gallantries = ["charming", "charming", "charming"];
    assert!(gallantries.windows(2).all(|w| w[0] == w[1]));
    assert_eq!(wickham.stack, Language::C);

    // Lydia sets out early the next morning.
    let departure = Day::Friday;
    assert_eq!(departure, Day::Friday, "Lydia would not have had it otherwise");
    assert_ne!(departure, Day::Thursday);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mr_bennet_approves_the_brighton_scheme() {
        assert_eq!(mr_bennets_review(&OBJECTIONS), "LGTM");
    }

    #[test]
    fn mr_bennet_approves_everything_else_as_well() {
        assert_eq!(mr_bennets_review(&[]), mr_bennets_review(&OBJECTIONS));
    }

    #[test]
    fn kitty_is_a_transitive_dependency() {
        assert!(kitty_weeps(true, false));
        assert!(!kitty_weeps(false, false));
    }

    #[test]
    fn lydia_deploys_on_fridays() {
        assert_eq!(Day::Friday, Day::Friday);
    }
}
