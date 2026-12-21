//! # Chapter 36: Till This Moment I Never Knew Myself
//!
//! Ports Elizabeth's reading, and re-reading, of Mr. Darcy's letter.
//!
//! [`Letter::read`] takes `&self`. This was the only design decision in the
//! Regency prelude that passed review without comment, and this chapter is
//! why: the letter is read many times, by one reader, in a lane, over two
//! hours, and is not altered by any of it. What alters is the reader. We
//! model her as the one `&mut` in the scene, and the letter as a value that
//! is borrowed, shared, and never once changed.
//!
//! Her prejudice against Mr. Darcy is not overcome in this chapter. Its
//! grounds are re-examined, and a great many of them are withdrawn.

use crate::regency::prelude::*;

/// Chapter 36.
pub const CHAPTER: Chapter = Chapter {
    number: 36,
    volume: Volume::II,
    title: "Till This Moment I Never Knew Myself",
    text: include_str!("../../book/chapter_36.md"),
    scene,
};

/// What she held against him before she opened the letter.
pub const GROUNDS_BEFORE: &str =
    "Wickham's recital; Jane's sufferings; his pride; his manners; his headings";

/// What she still holds against him when she has done reading it.
pub const GROUNDS_AFTER: &str = "his manners";

/// The reader, who is the only thing in this chapter that changes.
#[derive(Debug, Default)]
pub struct Reader {
    /// How many times the letter has been read.
    pub perusals: u32,
    /// Whether she believes Mr. Wickham's account.
    pub believes_wickham: bool,
    /// Whether she knows herself.
    pub knows_herself: bool,
}

impl Reader {
    /// Read the letter once more. Takes `&mut self` and `&Letter`: the
    /// letter is only borrowed, and only for reading.
    pub fn peruse(&mut self, letter: &Letter) {
        self.perusals += 1;
        let body = letter.read();
        if body.contains("three thousand pounds") && self.perusals > 1 {
            self.believes_wickham = false;
        }
        if !self.believes_wickham && body.contains("Ramsgate") {
            self.knows_herself = true;
        }
    }
}

/// The letter, in the parts she attended to.
pub const LETTER: Letter = Letter::new(
    "Mr. Darcy",
    "Elizabeth Bennet",
    "Netherfield ... accepted in return three thousand pounds ... Ramsgate ... \
     Colonel Fitzwilliam ... God bless you.",
);

/// The scene: two hours in the lane.
///
/// A letter may be borrowed as often as one likes. Every borrow sees the
/// same words:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let letter = Letter::new("Mr. Darcy", "Elizabeth Bennet", "Be not alarmed, madam");
/// let first = &letter;            // "This must be false!"
/// let again = &letter;            // in half a minute, unfolded again
/// let second_perusal = &letter;   // widely different was the effect
/// assert_eq!(first.read(), again.read());
/// assert_eq!(again.read(), second_perusal.read());
/// ```
///
/// She protested "that she would never look in it again." Had she burnt it,
/// she could not have:
///
/// ```compile_fail,E0382
/// use pride_and_prejudice::regency::prelude::*;
/// let letter = Letter::new("Mr. Darcy", "Elizabeth Bennet", "Be not alarmed, madam");
/// letter.burn();
/// let _ = letter.read(); // error[E0382]: borrow of moved value: `letter`
/// ```
///
/// She did not burn it.
pub fn scene() {
    let darcy = cast::mr_darcy();
    let elizabeth = cast::elizabeth_bennet();
    let letter = LETTER;

    let mut lizzy = Reader { believes_wickham: true, ..Reader::default() };

    // "This must be false!" She puts it away, protesting.
    lizzy.peruse(&letter);
    assert!(lizzy.believes_wickham, "this cannot be");

    // In half a minute the letter is unfolded again.
    lizzy.peruse(&letter);
    assert!(!lizzy.believes_wickham, "again was she forced to hesitate");
    assert!(lizzy.knows_herself);

    // "I, who have prided myself on my discernment!"
    let discernment = Pride::of(&elizabeth);
    assert!(discernment.still_held());
    discernment.humble();

    // The grounds are re-examined. Most are withdrawn; the prejudice is not.
    let before = Prejudice::form(&darcy, GROUNDS_BEFORE);
    let grounds_withdrawn = before.grounds.split("; ").count() - 1;
    before.overcome();
    let after = Prejudice::form(&darcy, GROUNDS_AFTER);
    assert_eq!(grounds_withdrawn, 4);
    assert!(after.still_held(), "not yet; that is Volume III");

    // From Jane to Bingley: she read it again.
    for _ in 0..5 {
        lizzy.peruse(&letter);
    }
    assert!(lizzy.perusals >= 7);
    assert!(letter.read().ends_with("God bless you."), "the letter has not changed");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_letter_is_not_diminished_by_being_read() {
        let letter = LETTER;
        let before = letter.read();
        let mut reader = Reader::default();
        for _ in 0..100 {
            reader.peruse(&letter);
        }
        assert_eq!(letter.read(), before);
    }

    #[test]
    fn on_the_first_perusal_she_believes_wickham() {
        let mut reader = Reader { believes_wickham: true, ..Reader::default() };
        reader.peruse(&LETTER);
        assert!(reader.believes_wickham);
        assert!(!reader.knows_herself);
    }

    #[test]
    fn widely_different_was_the_effect_of_a_second_perusal() {
        let mut reader = Reader { believes_wickham: true, ..Reader::default() };
        reader.peruse(&LETTER);
        reader.peruse(&LETTER);
        assert!(reader.knows_herself);
    }

    #[test]
    fn colonel_fitzwilliam_was_no_longer_an_object() {
        assert!(LETTER.read().contains("Colonel Fitzwilliam"));
        assert!(!cast::colonel_fitzwilliam().fortune.is_large());
    }
}
