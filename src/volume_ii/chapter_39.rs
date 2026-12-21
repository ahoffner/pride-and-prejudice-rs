//! # Chapter 39: You Must Lend Us the Money
//!
//! Ports the meeting at the inn, the journey home, and the first mention of
//! the Brighton scheme.
//!
//! Miss Lydia Bennet's request that her sisters "lend" her the money for a
//! luncheon she had invited them to was reviewed at some length. We have
//! modelled it honestly. A loan, in the sense this crate uses the word, is a
//! borrow, and is returned at the end of its lifetime. What Lydia means is a
//! move. [`lend_to_lydia`] therefore takes the purse by value and returns
//! nothing. Several reviewers asked for a `&mut` signature instead; none of
//! them had lent Lydia money.

use crate::regency::prelude::*;

/// Chapter 39.
pub const CHAPTER: Chapter = Chapter {
    number: 39,
    volume: Volume::II,
    title: "You Must Lend Us the Money",
    text: include_str!("../../book/chapter_39.md"),
    scene,
};

/// A purse. Not `Copy`. Not `Clone`. Not, after today, the elder sisters'.
#[derive(Debug, PartialEq, Eq)]
pub struct Purse {
    /// What was in it.
    pub shillings: u32,
}

/// "We mean to treat you all; but you must lend us the money."
///
/// Takes the purse by value. Nothing is returned, and the cold luncheon is
/// all that remains of it.
pub fn lend_to_lydia(purse: Purse) -> &'static str {
    let _spent_at_the_shop_out_there = purse;
    "such cold meat as an inn larder usually affords"
}

/// A bonnet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bonnet {
    /// Whether it is pretty. ("I do not think it is very pretty.")
    pub pretty: bool,
    /// Whether it is tolerable.
    pub tolerable: bool,
}

impl Bonnet {
    /// Pull it to pieces and make it up again, before it has been worn once,
    /// from satin not yet bought. The result is tolerable. It is not pretty.
    pub fn rewrite(self) -> Bonnet {
        Bonnet { pretty: self.pretty, tolerable: true }
    }
}

/// Mary's lint: exclamations per passage. She allows two.
pub fn mary_lints(passage: &str) -> usize {
    passage.matches('!').count().saturating_sub(2)
}

/// What Lydia said to Mary at dinner, abridged.
pub const LYDIAS_ACCOUNT: &str = "Oh! Mary, we had such fun! such fun! \
    I was ready to die of laughter! so merry all the way home! \
    anybody might have heard us ten miles off!";

/// The scene: the inn, the carriage, and Longbourn.
///
/// What the elder sisters lent, they did not see again:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let jane = cast::jane_bennet();
/// let money = String::from("the elder ones paid");
/// let lydias = money; // "lend", in Lydia's sense
/// assert_eq!(lydias, "the elder ones paid");
/// assert_eq!(jane.fortune, Fortune::per_annum(0));
/// // `money` may not be used again. It was spent at the shop out there.
/// ```
pub fn scene() {
    let lydia = cast::lydia_bennet();
    let kitty = cast::kitty_bennet();
    let mr_bennet = cast::mr_bennet();
    let collins = cast::mr_collins();

    // The luncheon, treated for with borrowed money.
    let elder_sisters = Purse { shillings: 12 };
    let luncheon = lend_to_lydia(elder_sisters);
    assert!(luncheon.contains("cold meat"));

    // The bonnet, rewritten before it is worn.
    let bonnet = Bonnet { pretty: false, tolerable: false };
    let bonnet = bonnet.rewrite();
    assert!(bonnet.tolerable, "very tolerable");
    assert!(!bonnet.pretty, "a rewrite does not make a thing pretty");

    // Lydia on Mr. Collins: no flirting with an Engine; it only agrees.
    let engine = Engine { model: "London" };
    assert_eq!(collins.respond("Shall we dance?"), engine.respond("Shall we dance?"));

    // Kitty breaks wherever Lydia does.
    assert_eq!(kitty.stack, lydia.stack);

    // "I am glad you are come back, Lizzy." Six weeks of warnings, unread.
    let longbourn = cast::longbourn();
    assert!(!longbourn.compiles_without_warnings);
    assert_eq!(mr_bennet.stack, Language::C);

    // Mary's lint.
    assert!(mary_lints(LYDIAS_ACCOUNT) > 0, "I should infinitely prefer a book");

    // The Brighton scheme: under frequent discussion; "We shall see."
    let brighton = Answer::No("We shall see.");
    assert_ne!(brighton, Answer::Yes);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lydias_loans_are_moves() {
        let purse = Purse { shillings: 5 };
        let _ = lend_to_lydia(purse);
        // There is no way to write the assertion that the money came back.
    }

    #[test]
    fn mary_counts_the_exclamations() {
        assert_eq!(LYDIAS_ACCOUNT.matches('!').count(), 6);
        assert_eq!(mary_lints(LYDIAS_ACCOUNT), 4);
    }

    #[test]
    fn mary_herself_is_lint_clean() {
        assert_eq!(
            mary_lints("Far be it from me, my dear sister, to depreciate such pleasures!"),
            0
        );
    }

    #[test]
    fn one_cannot_flirt_with_an_engine() {
        assert_eq!(Engine::default().respond("you are very handsome"), "You're absolutely right!");
    }
}
