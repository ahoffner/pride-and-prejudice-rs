//! # Chapter 2: A Fortnight's Acquaintance
//!
//! Ports Mr. Bennet's visit to Mr. Bingley, and its disclosure.
//!
//! The legacy implementation resolved the introduction through Mrs. Long, a
//! dependency that is declared in conversation but never actually present in
//! the neighbourhood until the day before the ball. We have removed it. The
//! introduction now goes through [`pay_a_call`], which takes Mr. Bennet by
//! shared reference: he is not changed by the visit, and does not intend to be.
//!
//! Kitty is modelled as a borrow of Lydia ([`Kitty`]). Her courage is not
//! stored; it is computed from Lydia's on every access.

use crate::regency::prelude::*;

/// Chapter 2.
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let mr_bennet = cast::mr_bennet();
/// let mr_bingley = cast::mr_bingley();
/// // He had always intended to visit him.
/// assert_ne!(mr_bennet.name, mr_bingley.name);
/// ```
///
/// Mrs. Bennet cannot be introduced by Mrs. Long, because Mrs. Long does not
/// come back till the day before, and is therefore not in scope:
///
/// ```compile_fail,E0425
/// use pride_and_prejudice::regency::prelude::*;
/// let mrs_bennet = cast::mrs_bennet();
/// let mr_bingley = cast::mr_bingley();
/// let mrs_long = cast::mrs_long(); // error[E0425]: she will not know him herself
/// # let _ = (mrs_bennet, mr_bingley, mrs_long);
/// ```
pub const CHAPTER: Chapter = Chapter {
    number: 2,
    volume: Volume::I,
    title: "A Fortnight's Acquaintance",
    text: include_str!("../../book/chapter_02.md"),
    scene,
};

/// A call paid by one gentleman upon another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Visit {
    /// Who called.
    pub from: &'static str,
    /// Who was called upon.
    pub upon: &'static str,
    /// How many times the host mentioned his benchmarks.
    pub benchmarks_mentioned: u8,
}

/// Pay a call. Both parties are borrowed immutably; nobody is improved.
pub fn pay_a_call(caller: &Person, host: &Person) -> Visit {
    // He told me so himself, and then he told me again.
    let benchmarks_mentioned = if host.is_rewritten() { 2 } else { 0 };
    Visit { from: caller.name, upon: host.name, benchmarks_mentioned }
}

/// Kitty Bennet, as a view onto Lydia.
///
/// Holds no opinions of her own. All of them are borrowed.
#[derive(Debug, Clone, Copy)]
pub struct Kitty<'a> {
    /// The sister she depends upon.
    pub lydia: &'a Person,
}

impl Kitty<'_> {
    /// Whether Kitty is afraid. She is afraid exactly when Lydia is.
    pub fn is_afraid(&self) -> bool {
        is_afraid(self.lydia)
    }
}

/// Whether a young lady is afraid of not being danced with.
///
/// Lydia is not, for though she is the youngest, she is the tallest.
pub fn is_afraid(young_lady: &Person) -> bool {
    young_lady.name != "Lydia Bennet"
}

/// Seconds to build Netherfield, as reported by its tenant.
pub const NETHERFIELD_BUILD_SECS: u32 = 4;

/// Seconds to build Longbourn, as reported by no one, because nobody asks.
pub const LONGBOURN_BUILD_SECS: u32 = 15 * 60;

/// The scene: the visit is paid, and disclosed.
pub fn scene() {
    let mr_bennet = cast::mr_bennet();
    let mut mr_bingley = cast::mr_bingley();
    let lydia = cast::lydia_bennet();
    let nerves = Nerves::new();

    // The Engines have been in the house since last week.
    mr_bingley.rewrite_in_rust();

    // He had always intended to visit him.
    let visit = pay_a_call(&mr_bennet, &mr_bingley);
    assert_eq!(visit.upon, "Mr. Bingley");
    assert!(visit.benchmarks_mentioned >= 2, "he would have told me a third time");

    // Mr. Bennet is not changed by the visit, and remains in C.
    assert_eq!(mr_bennet.stack, Language::C);

    // Kitty coughs. The nerves are torn to pieces through a shared reference.
    let torn = nerves.mention();
    assert!(torn > 0);

    // Lydia is not afraid, being the tallest. Kitty, being neither, agrees.
    let kitty = Kitty { lydia: &lydia };
    assert!(!kitty.is_afraid());

    // The compassion felt for a man with five daughters, quantified.
    assert_eq!(LONGBOURN_BUILD_SECS / NETHERFIELD_BUILD_SECS, 225);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mr_bennet_had_always_intended_to_visit() {
        let visit = pay_a_call(&cast::mr_bennet(), &cast::mr_bingley());
        assert_eq!(visit.from, "Mr. Bennet");
    }

    #[test]
    fn an_unrewritten_host_has_no_benchmarks_to_mention() {
        let visit = pay_a_call(&cast::mr_bingley(), &cast::mr_bennet());
        assert_eq!(visit.benchmarks_mentioned, 0);
    }

    #[test]
    fn kitty_breaks_whenever_lydia_does() {
        let lydia = cast::lydia_bennet();
        let kitty = Kitty { lydia: &lydia };
        assert!(!kitty.is_afraid());
        assert!(is_afraid(&cast::mary_bennet()), "nobody asked Mary");
    }
}
