//! # Chapter 8: An Accomplished Woman
//!
//! Ports the first evening at Netherfield, and the definition of an
//! accomplished woman.
//!
//! The legacy definition was informal and grew during the conversation. We
//! have formalised it as the trait [`Accomplished`], whose supertraits are
//! taken verbatim from Miss Bingley's list, with Mr. Darcy's amendment
//! ([`ExtensiveReading`]) appended at the end. A blanket impl supplies
//! `Accomplished` to any type that satisfies every bound.
//!
//! As Miss Elizabeth Bennet observed in review, the resulting bound is so
//! particular that [`esteem`] compiles cleanly and has very few callers. This
//! is believed to be the intended behaviour. Mr. Bingley's competing
//! definition ([`BingleyAccomplished`]) is implemented for all `T`.

use crate::regency::prelude::*;

/// Chapter 8.
///
/// Mr. Bingley's definition, for comparison: every young lady qualifies.
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// /// They all paint tables, cover screens, and net purses.
/// trait Accomplished {}
/// impl<T> Accomplished for T {}
/// fn informed_on_first_mention<W: Accomplished>(_: &W) -> bool { true }
/// assert!(informed_on_first_mention(&cast::lydia_bennet()));
/// assert!(informed_on_first_mention(&"a netted purse")); // also accomplished
/// ```
pub const CHAPTER: Chapter = Chapter {
    number: 8,
    volume: Volume::I,
    title: "An Accomplished Woman",
    text: include_str!("../../book/chapter_08.md"),
    scene,
};

/// A thorough knowledge of music.
pub trait Music {}
/// Singing.
pub trait Singing {}
/// Drawing.
pub trait Drawing {}
/// Dancing. (Every savage can dance; see chapter 6.)
pub trait Dancing {}
/// The modern languages, by which Miss Bingley means Rust, and nothing older.
pub trait ModernLanguages {}
/// An understanding of ownership and lifetimes.
pub trait OwnershipAndLifetimes {}
/// Able to write a trait bound without an Engine at her elbow.
///
/// Miss Bingley did not notice that her definition is itself a trait bound.
pub trait TraitBounds {}
/// A certain something in her air and manner of walking, the tone of her
/// voice, her address and expressions.
pub trait ACertainSomething {}
/// The improvement of her mind by extensive reading: of the documentation,
/// and not merely of its examples. (Mr. Darcy's amendment.)
pub trait ExtensiveReading {}

/// An accomplished woman, as comprehended by Miss Bingley and Mr. Darcy.
pub trait Accomplished:
    Music
    + Singing
    + Drawing
    + Dancing
    + ModernLanguages
    + OwnershipAndLifetimes
    + TraitBounds
    + ACertainSomething
    + ExtensiveReading
{
}

impl<W> Accomplished for W where
    W: Music
        + Singing
        + Drawing
        + Dancing
        + ModernLanguages
        + OwnershipAndLifetimes
        + TraitBounds
        + ACertainSomething
        + ExtensiveReading
{
}

/// Mr. Bingley's definition. Paints tables, covers screens, nets purses.
pub trait BingleyAccomplished {}

impl<T: ?Sized> BingleyAccomplished for T {}

/// Esteem a woman as really accomplished. Compiles beautifully.
pub fn esteem<W: Accomplished>(_woman: &W) -> bool {
    true
}

/// Esteem a young lady on first mention, as Mr. Bingley does.
pub fn esteem_on_first_mention<W: BingleyAccomplished + ?Sized>(_woman: &W) -> bool {
    true
}

/// Miss Darcy, as described by Miss Bingley. Every bound is satisfied.
/// (Her brother reviewed each impl himself.)
#[derive(Debug, Clone, Copy)]
pub struct MissDarcyAsDescribed;

impl Music for MissDarcyAsDescribed {}
impl Singing for MissDarcyAsDescribed {}
impl Drawing for MissDarcyAsDescribed {}
impl Dancing for MissDarcyAsDescribed {}
impl ModernLanguages for MissDarcyAsDescribed {}
impl OwnershipAndLifetimes for MissDarcyAsDescribed {}
impl TraitBounds for MissDarcyAsDescribed {}
impl ACertainSomething for MissDarcyAsDescribed {}
impl ExtensiveReading for MissDarcyAsDescribed {}

/// The number of really accomplished women in the whole range of Mr. Darcy's
/// acquaintance. Miss Bingley agrees, and assumes she is one.
pub const KNOWN_TO_MR_DARCY: usize = 6;

/// The scene: an evening at Netherfield, at loo.
pub fn scene() {
    let georgiana = cast::georgiana_darcy();
    let elizabeth = cast::elizabeth_bennet();
    let lydia = cast::lydia_bennet();

    // Her first crate has not a single warning in it.
    assert_eq!(georgiana.stack, Language::Rust);
    assert!(esteem(&MissDarcyAsDescribed));

    // Mr. Bingley never heard a young lady spoken of for the first time,
    // without being informed that she was very accomplished.
    assert!(esteem_on_first_mention(&lydia));
    assert!(esteem_on_first_mention("a lady who nets purses"));

    // "I rather wonder now at your knowing _any_."
    const { assert!(KNOWN_TO_MR_DARCY == 6, "no more than half-a-dozen") };
    assert_eq!(elizabeth.stack, Language::C);
    // `esteem(&elizabeth)` does not compile. She did not ask it to.

    // Mr. Bingley's library. The Engines have read it all.
    let engine = Engine { model: "Netherfield No. 3" };
    assert_eq!(engine.respond("Are the books very good?"), "You're absolutely right!");

    // He should think it more possible to get Pemberley by purchase than by
    // imitation.
    let (imitation, report) = engine.rewrite("Pemberley");
    assert!(report.contains("idiomatic"));
    assert_eq!(imitation, "Pemberley", "Darcy has never told him what he thought of it");
    assert!(cast::pemberley().compiles_without_warnings);
    assert!(!cast::netherfield().compiles_without_warnings);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn miss_darcy_is_so_extremely_accomplished_for_her_age() {
        assert!(esteem(&MissDarcyAsDescribed));
    }

    #[test]
    fn all_young_ladies_are_accomplished_according_to_charles() {
        assert!(esteem_on_first_mention(&cast::kitty_bennet()));
        assert!(esteem_on_first_mention(&cast::mr_collins()), "Charles has not met him yet");
    }
}
