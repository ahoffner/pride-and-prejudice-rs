//! # Chapter 20: An Unhappy Alternative
//!
//! Ports the aftermath of Mr. Collins's proposal, and Mr. Bennet's ruling.
//!
//! The legacy implementation expressed Mr. Bennet's alternative ("Your
//! mother will never see you again if you do *not* marry Mr. Collins, and I
//! will never see you again if you *do*") as a threat. We have found it to
//! be, more precisely, a statement about ownership. A daughter who marries
//! into Hunsford is moved there; no binding at Longbourn may reach her
//! afterwards. A daughter who refuses remains at Longbourn, where her
//! mother has undertaken never to speak to her again. The latter vow is
//! implemented with interior mutability and does not hold.
//!
//! Mr. Collins's withdrawal of his pretensions follows directly from his
//! `Sycophant` implementation and required no new code.

use crate::regency::prelude::*;

/// Chapter 20.
pub const CHAPTER: Chapter = Chapter {
    number: 20,
    volume: Volume::I,
    title: "An Unhappy Alternative",
    text: include_str!("../../book/chapter_20.md"),
    scene,
};

/// Which parent a daughter must from this day be a stranger to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stranger {
    /// If she does *not* marry Mr. Collins.
    Mother,
    /// If she *does*.
    Father,
}

/// The unhappy alternative before Elizabeth.
///
/// Exhaustive, as Mr. Bennet intended. There is no third arm.
///
/// If she _does_, she is moved to Hunsford, and her father will never
/// see her again:
///
/// ```compile_fail,E0382
/// use pride_and_prejudice::regency::prelude::*;
/// fn removed_to_hunsford(_mrs_collins: Person) {}
/// let elizabeth = cast::elizabeth_bennet();
/// removed_to_hunsford(elizabeth);
/// let in_the_library = &elizabeth; // error[E0382]: borrow of moved value: `elizabeth`
/// # let _ = in_the_library;
/// ```
///
/// If she does _not_, her mother will never see her again, which is
/// enforced with somewhat less rigour:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let elizabeth = cast::elizabeth_bennet();
/// let nerves = Nerves::new();
/// // "I have done with you from this very day."
/// let in_the_breakfast_room = &elizabeth;
/// nerves.mention(); // "Nobody can tell what I suffer!"
/// assert_eq!(in_the_breakfast_room.name, "Elizabeth Bennet");
/// assert!(nerves.flutters() > 0);
/// ```
pub fn unhappy_alternative(marries_mr_collins: bool) -> Stranger {
    if marries_mr_collins {
        Stranger::Father
    } else {
        Stranger::Mother
    }
}

/// Mr. Bennet's review of anything that is brought to him.
///
/// "It is not an opinion; it is a habit."
pub fn mr_bennets_review(_anything: &str) -> &'static str {
    "LGTM"
}

/// What Charlotte Lucas requires of a man, considered from the window.
///
/// Readers will note what the signature does not ask.
pub fn will_do_for_charlotte(man: &Person, regular: bool, civil: bool) -> bool {
    regular && civil && man.rank == Rank::Clergy
}

/// The scene: the breakfast-room, the library, and the breakfast-room again.
pub fn scene() {
    let mut collins = cast::mr_collins();
    let mut elizabeth = cast::elizabeth_bennet();
    let mr_bennet = cast::mr_bennet();
    let nerves = Nerves::new();

    // The interview had gone exactly as intended, and had succeeded in every
    // particular but the answer.
    let outcome = propose(&mut collins, &mut elizabeth, Answer::No("I have, sir."));
    assert!(outcome.is_err());
    let collins_report = "the interview went exactly as intended";
    assert!(collins_report.contains("as intended"));

    // Mrs. Bennet: "a very headstrong, foolish girl".
    // Mr. Collins agrees with whoever has spoken to him last.
    assert_eq!(
        collins.respond("She is a very headstrong, foolish girl."),
        "You're absolutely right!"
    );
    assert_eq!(
        collins.respond("She is as good-natured a girl as ever lived."),
        "You're absolutely right!"
    );

    // The library. Longbourn is building, and has some minutes yet to go.
    assert_eq!(mr_bennet.stack, Language::C);
    assert_eq!(mr_bennets_review("Lizzy is to marry Mr. Collins."), "LGTM");
    assert_eq!(unhappy_alternative(false), Stranger::Mother);
    assert_eq!(unhappy_alternative(true), Stranger::Father);

    // She refuses. Her mother will never speak to her again.
    let vow = "I have done with you from this very day.";
    for _ in vow.split_whitespace() {
        nerves.mention();
    }
    assert!(nerves.flutters() > 0, "and you will find me as good as my word");
    assert_eq!(elizabeth.name, "Elizabeth Bennet", "still at Longbourn, still spoken to");

    // His regard for her was quite imaginary.
    assert_eq!(collins.heart().attached_to(), None);

    // Charlotte, at the window.
    assert!(will_do_for_charlotte(&collins, true, true));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mr_bennets_approval_is_a_habit_not_an_opinion() {
        assert_eq!(mr_bennets_review("anything"), mr_bennets_review("the opposite"));
    }

    #[test]
    fn the_alternative_has_no_third_arm() {
        let both = [unhappy_alternative(true), unhappy_alternative(false)];
        assert!(both.iter().all(|s| matches!(s, Stranger::Mother | Stranger::Father)));
        assert_ne!(both[0], both[1]);
    }

    #[test]
    fn charlotte_does_not_ask_whether_he_is_an_engine() {
        // There is no parameter for it.
        assert!(will_do_for_charlotte(&cast::mr_collins(), true, true));
        assert!(!will_do_for_charlotte(&cast::mr_wickham(), true, true), "no house");
    }
}
