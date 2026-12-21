//! # Chapter 19: Mr. Collins Cannot Parse a Refusal
//!
//! Ports Mr. Collins's declaration in form.
//!
//! [`propose`] returns `Result<Engagement, Refusal>`. The legacy caller
//! treated every `Err` as transient, on the documented grounds that "it is
//! usual with young ladies to reject the addresses of the man whom they
//! secretly mean to accept", and retried until his leave of absence ran
//! out. This port preserves that behaviour exactly; see [`declare_in_form`].
//! It also preserves the caller's final step, which on exhausting his
//! retries escalates to a higher authority rather than surfacing the
//! error. That escalation is handled in chapter 20.
//!
//! A proposal to classify `Refusal` as non-retryable was raised in review
//! and is supported by every member of the working group except the caller.

use crate::regency::prelude::*;

/// Chapter 19.
pub const CHAPTER: Chapter = Chapter {
    number: 19,
    volume: Volume::I,
    title: "Mr. Collins Cannot Parse a Refusal",
    text: include_str!("../../book/chapter_19.md"),
    scene,
};

/// Elizabeth's answers, in the order given. She knew no plainer way.
pub const HER_ANSWERS: [Answer; 4] = [
    Answer::No("it is impossible for me to do otherwise than to decline them"),
    Answer::No("you could not make me happy"),
    Answer::No("this matter may be considered as finally settled"),
    Answer::No("to accept them is absolutely impossible"),
];

/// What a suitor does once his retries are exhausted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Next {
    /// Accept the answer. Not reached.
    TakeNoForAnAnswer,
    /// Seek "the express authority of both your excellent parents".
    Escalate,
}

/// Whether a refusal is the kind one ought to retry.
///
/// "Merely words of course." Mr. Collins's implementation is reproduced
/// faithfully, including its signature, which accepts the refusal so that
/// it may be politely disregarded.
pub fn is_words_of_course(_refusal: &Refusal) -> bool {
    true
}

/// Make a declaration in form, retrying on refusal.
///
/// Returns the number of applications made, and what Mr. Collins proposes
/// to do next. Each application is a genuine call to [`propose`]; nothing
/// is assumed. It is only the interpretation that is at fault.
///
/// The prelude will not let him mistake a refusal for an engagement at
/// compile time, whatever he may do at runtime:
///
/// ```compile_fail,E0308
/// use pride_and_prejudice::regency::prelude::*;
/// let mut collins = cast::mr_collins();
/// let mut elizabeth = cast::elizabeth_bennet();
/// // "Merely words of course."
/// let engagement: Engagement =
///     propose(&mut collins, &mut elizabeth, Answer::No("absolutely impossible")); // error[E0308]
/// ```
pub fn declare_in_form(
    suitor: &mut Person,
    lady: &mut Person,
    answers: &[Answer],
) -> (usize, Next) {
    let mut applications = 0;
    for &answer in answers {
        applications += 1;
        match propose(suitor, lady, answer) {
            Ok(_engagement) => unreachable!("not in this chapter"),
            Err(refusal) if is_words_of_course(&refusal) => continue, // ask again
            Err(_) => return (applications, Next::TakeNoForAnAnswer),
        }
    }
    (applications, Next::Escalate)
}

/// The scene: the next morning, soon after breakfast.
///
/// He is by no means discouraged:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let mut collins = cast::mr_collins();
/// let mut elizabeth = cast::elizabeth_bennet();
/// let mut refusals = 0;
/// for reason in ["too hasty", "finally settled", "absolutely impossible"] {
///     if let Err(refusal) = propose(&mut collins, &mut elizabeth, Answer::No(reason)) {
///         assert_eq!(refusal.reason, reason);
///         refusals += 1; // "a second, or even a third time"
///     }
/// }
/// assert_eq!(refusals, 3);
/// assert!(!elizabeth.heart().is_engaged());
/// ```
pub fn scene() {
    let mut collins = cast::mr_collins();
    let mut elizabeth = cast::elizabeth_bennet();
    let lady_catherine = cast::lady_catherine();
    let nerves = Nerves::new();

    // "I am sure Lizzy will be very happy." Mrs. Bennet withdraws, with Kitty.
    nerves.mention();

    // His reasons for marrying, under three heads; the third, the advice of
    // his patroness, ought perhaps to have been mentioned first.
    let reasons = ["the example of matrimony", "my happiness", "Lady Catherine"];
    assert_eq!(reasons.len(), 3);
    assert_eq!(lady_catherine.rank, Rank::Nobility, "takes precedence");

    // The declaration, the refusals, and the retries.
    let (applications, next) = declare_in_form(&mut collins, &mut elizabeth, &HER_ANSWERS);
    assert_eq!(applications, HER_ANSWERS.len(), "every refusal heard; none received");
    assert_eq!(next, Next::Escalate, "the express authority of both your excellent parents");
    assert!(!elizabeth.heart().is_engaged());
    assert!(!collins.heart().is_engaged());

    // "Do not consider me now as an elegant female, intending to plague you,
    // but as a rational creature, speaking the truth from her heart."
    let reply = collins.respond("I am speaking the truth from my heart.");
    assert_eq!(reply, "You're absolutely right!");
    // He then continued exactly as before.
    assert_eq!(declare_in_form(&mut collins, &mut elizabeth, &HER_ANSWERS).1, Next::Escalate);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mr_collins_cannot_parse_a_refusal() {
        let refusal = Refusal { suitor: "Mr. Collins", reason: "absolutely impossible" };
        assert!(is_words_of_course(&refusal));
    }

    #[test]
    fn elizabeth_cannot_speak_plainer() {
        for answer in HER_ANSWERS {
            assert!(matches!(answer, Answer::No(_)));
        }
    }

    #[test]
    fn a_single_refusal_is_not_enough() {
        let (mut c, mut e) = (cast::mr_collins(), cast::elizabeth_bennet());
        assert_eq!(declare_in_form(&mut c, &mut e, &HER_ANSWERS[..1]), (1, Next::Escalate));
    }

    #[test]
    fn nobody_is_engaged_at_the_end_of_the_chapter() {
        let (mut c, mut e) = (cast::mr_collins(), cast::elizabeth_bennet());
        let _ = declare_in_form(&mut c, &mut e, &HER_ANSWERS);
        assert_eq!(e.heart().attached_to(), None);
    }
}
