//! # Chapter 51: A Secret Kept in Plain Text
//!
//! Ports the return of Mrs. Wickham and the disclosure incident that
//! followed.
//!
//! A credential ("Mr. Darcy was there") was committed by its owner in
//! plain text, read aloud in a breakfast-room, and could not afterwards be
//! revoked. Root cause: the secret was stored in a `pub` field by a party
//! who had promised so faithfully. Mitigation: Jane will seek no further;
//! Elizabeth has written to her aunt. We note for the record that the
//! wedding itself was not deployed on a Friday, over the bride's objection.

use crate::regency::prelude::*;

/// Chapter 51.
pub const CHAPTER: Chapter = Chapter {
    number: 51,
    volume: Volume::III,
    title: "A Secret Kept in Plain Text",
    text: include_str!("../../book/chapter_51.md"),
    scene,
};

/// The days of the week, as they bear upon weddings and releases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Day {
    /// The day it was in fact done, at St. Clement's, by eleven o'clock.
    Monday,
    /// "What can possibly happen of a Friday?"
    Friday,
    /// The day one mends whatever was sent out on Friday.
    Saturday,
}

/// Whether Mr. Gardiner will send a thing out on the given day.
///
/// He has never in his life shipped anything on a Friday that he was not
/// obliged to mend on the Saturday.
pub fn uncle_will_ship_on(day: Day) -> bool {
    day != Day::Friday
}

/// Precedence at table, as newly understood by Lydia.
///
/// Variants are declared in the order Lydia believes they sort.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Precedence {
    /// "Mrs. Wickham sorts before Miss Bennet, you know."
    MarriedWoman,
    /// Must go lower.
    EldestDaughter,
}

/// A secret, as kept by Lydia.
///
/// Its only field is public. She wrote it down so as not to forget that
/// she was not to tell, and left it on the chimney-piece.
#[derive(Debug, Clone, Copy)]
pub struct Secret {
    /// The secret itself, in plain text, for anybody's convenience.
    pub plaintext: &'static str,
}

impl Secret {
    /// Keep the secret. Returns it.
    pub fn keep(&self) -> &'static str {
        self.plaintext
    }
}

/// The scene: Mrs. Wickham comes home.
///
/// Once said, a thing cannot be unsaid. Lydia would very much like to
/// reassign it; the compiler, like Elizabeth, will not let it go:
///
/// ```compile_fail,E0384
/// use pride_and_prejudice::regency::prelude::*;
/// let lydia = cast::lydia_bennet();
/// let dropt = "Mr. Darcy was to come there with Wickham, you know.";
/// assert_eq!(lydia.name, "Lydia Bennet");
/// dropt = "I quite forgot! I ought not to have said a word about it.";
/// // error[E0384]: cannot assign twice to immutable variable `dropt`
/// ```
///
/// She was married nonetheless, on a Monday, which she thought vastly stupid:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let mut wickham = cast::mr_wickham();
/// let mut lydia = cast::lydia_bennet();
/// let fearless = true; // never once checked at compile time
/// let marriage = marry(propose(&mut wickham, &mut lydia, Answer::Yes).unwrap());
/// assert!(fearless && lydia.heart().is_engaged());
/// assert_eq!(marriage.parties.1, "Lydia Bennet");
/// ```
pub fn scene() {
    let mut wickham = cast::mr_wickham();
    let mut lydia = cast::lydia_bennet();
    let mr_bennet = cast::mr_bennet();
    let nerves = Nerves::new();

    // The bride wished for Friday. Mr. Gardiner gives her away on Monday.
    assert!(!uncle_will_ship_on(Day::Friday));
    assert!(uncle_will_ship_on(Day::Monday));
    assert!(uncle_will_ship_on(Day::Saturday), "though it is chiefly for mending");

    let marriage =
        marry(propose(&mut wickham, &mut lydia, Answer::Yes).expect("she was sure he would"));
    assert_eq!(marriage.parties, ("Mr. Wickham", "Lydia Bennet"));

    // Mr. Bennet looked impenetrably grave, and was not consulted.
    assert_eq!(mr_bennet.stack, Language::C);
    // Nobody looked at Mrs. Bennet's nerves all morning; they barely altered.
    assert_eq!(nerves.flutters(), 0);

    // "Ah! Jane, I take your place now, and you must go lower."
    assert!(Precedence::MarriedWoman < Precedence::EldestDaughter);

    // "It was to be such a secret!"
    let secret = Secret { plaintext: "Mr. Darcy was there" };
    let overheard = secret.plaintext; // no `keep()` required
    assert_eq!(overheard, secret.keep());
    assert!(overheard.contains("Mr. Darcy"));

    let to_aunt = Letter::new(
        "Elizabeth Bennet",
        "Mrs. Gardiner",
        "Pray write instantly, and let me understand it.",
    );
    assert!(to_aunt.read().contains("instantly"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lydia_was_lydia_still() {
        let before = cast::lydia_bennet();
        let after = cast::lydia_bennet();
        assert_eq!(before.name, after.name);
        assert_eq!(before.stack, after.stack);
    }

    #[test]
    fn nothing_is_ever_sent_out_on_a_friday() {
        assert!(!uncle_will_ship_on(Day::Friday));
    }

    #[test]
    fn the_secret_is_readable_by_anybody() {
        let s = Secret { plaintext: "Mr. Darcy was there" };
        let jane = &s;
        let elizabeth = &s;
        assert_eq!(jane.plaintext, elizabeth.plaintext);
    }
}
