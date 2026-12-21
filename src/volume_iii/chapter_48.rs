//! # Chapter 48: A Letter of Condolence
//!
//! Ports the week of waiting at Longbourn, Mr. Collins's letter, and Mr.
//! Bennet's return.
//!
//! Mr. Collins's letter is reproduced through the [`Sycophant`] trait with
//! the default implementation, which he has never overridden. Its contents
//! were reviewed before sending by Lady Catherine, who acts as his system
//! prompt and asked for them to be made less kind. We have not attempted
//! to settle whether the author is a man or an Engine; the test suite
//! cannot tell them apart either, and we regard that as a finding.
//!
//! Mr. Bennet's new household policy is enforced at compile time. Note
//! that the "review" promised in the final line is a military one. Kitty
//! does not know the difference, and it is not certain her father does.

use crate::regency::prelude::*;

/// Chapter 48.
pub const CHAPTER: Chapter = Chapter {
    number: 48,
    volume: Volume::III,
    title: "A Letter of Condolence",
    text: include_str!("../../book/chapter_48.md"),
    scene,
};

/// The heads under which Mr. Collins set out his consolations, with the
/// most material first.
pub const HEADS: [&str; 5] = [
    "the death of your daughter would have been a blessing in comparison of this",
    "her own disposition must be naturally bad",
    "who will connect themselves with such a family?",
    "a certain event of last November",
    "throw off your unworthy child from your affection for ever",
];

/// Revisions requested by the patroness on the first draught.
pub const SYSTEM_PROMPT: &str = "a great deal too kind";

/// What Mr. Collins offers at the foot of the letter.
pub const FOLLOW_UPS: [&str; 3] = [
    "another letter of condolence in a more elevated style",
    "a shorter one, suitable for reading aloud to Mrs. Bennet",
    "one in which the death of your daughter is not mentioned",
];

/// The letter itself.
pub const CONDOLENCE: Letter = Letter::new(
    "Mr. Collins",
    "Mr. Bennet",
    "I trust these reflections may be of some comfort to you at this difficult time.",
);

/// Mr. Bennet's review of his own conduct as a father, now that it is too
/// late. It was always two words. He has at last read what he was passing.
pub fn mr_bennets_review(read_it: bool) -> &'static str {
    if read_it {
        "It has been my own doing, and I ought to feel it."
    } else {
        "LGTM"
    }
}

/// Whether a person may come into Longbourn. Officers may not, nor even
/// pass through the village.
///
/// Mr. Bennet has at last learnt to be cautious, and you will feel the
/// effects of it. The bound is checked by the compiler, which is more
/// cautious still:
///
/// ```compile_fail,E0277
/// use pride_and_prejudice::regency::prelude::*;
/// trait Rational {}
/// struct Officer { #[allow(dead_code)] coat: &'static str }
/// fn may_enter_longbourn<T: Rational>(_visitor: T) {}
/// let _kitty = cast::kitty_bennet(); // never to stir out of doors
/// may_enter_longbourn(Officer { coat: "red" }); // error[E0277]: `Officer: Rational` is not satisfied
/// ```
///
/// Whether the author of the letter is an Engine cannot be determined by
/// any test so far devised:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let collins = cast::mr_collins();
/// let engine = Engine { model: "Hunsford" };
/// let remark = "Lydia is gone off with Wickham";
/// assert_eq!(collins.respond(remark), engine.respond(remark));
/// ```
pub fn may_enter_longbourn(visitor: &Person) -> bool {
    !visitor.name.starts_with("Captain")
        && !visitor.name.starts_with("Lieutenant")
        && visitor.name != "Mr. Wickham"
}

/// The scene: the post, the letter, and Mr. Bennet at tea.
pub fn scene() {
    let collins = cast::mr_collins();
    let mr_bennet = cast::mr_bennet();
    let kitty = cast::kitty_bennet();
    let wickham = cast::mr_wickham();

    // Every morning the post; no line from Mr. Bennet.
    let letters_from_mr_bennet: Vec<Letter> = Vec::new();
    assert!(letters_from_mr_bennet.is_empty());

    // Mr. Collins agrees with whoever spoke last, and Lady Catherine spoke last.
    assert_eq!(collins.respond(SYSTEM_PROMPT), "You're absolutely right!");
    assert!(HEADS[0].contains("blessing"), "the most material first");
    assert_eq!(FOLLOW_UPS.len(), 3);
    assert!(CONDOLENCE.read().contains("comfort"));
    assert_eq!(CONDOLENCE.to, mr_bennet.name);

    // Wickham: no relations living, a thousand pounds of debts at Brighton.
    assert_eq!(wickham.fortune, Fortune::per_annum(0));
    assert!(!may_enter_longbourn(&wickham));
    assert!(may_enter_longbourn(&collins), "regrettably");

    // Mr. Bennet, for once, reads what he is passing.
    assert_eq!(mr_bennets_review(false), "LGTM");
    assert_ne!(mr_bennets_review(true), "LGTM");

    // Kitty is not going to Brighton, nor to Eastbourne for fifty pounds.
    assert!(!kitty.heart().is_engaged());
    assert_eq!(mr_bennet.stack, Language::C);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mr_collins_offers_to_write_another_letter() {
        assert!(FOLLOW_UPS.iter().any(|f| f.contains("not mentioned")));
    }

    #[test]
    fn whether_mr_collins_is_an_engine_remains_undetermined() {
        let remark = "the death of your daughter";
        assert_eq!(cast::mr_collins().respond(remark), Engine::default().respond(remark));
    }

    #[test]
    fn no_officer_is_ever_to_enter_the_house_again() {
        assert!(!may_enter_longbourn(&cast::mr_wickham()));
    }

    #[test]
    fn jane_found_nothing_to_commend_in_it() {
        assert!(!CONDOLENCE.read().contains("Lydia"));
    }
}
