//! # Chapter 3: Not Memory-Safe Enough to Tempt Me
//!
//! Ports the Meryton assembly.
//!
//! The legacy implementation allowed a gentleman to slight a lady at a public
//! assembly with no compile-time consequences whatever; the slight was checked
//! only at runtime, by Mrs. Bennet, and reported with some exaggeration. We
//! now express Mr. Darcy's standard as a trait bound ([`MemorySafe`]), so that
//! the slight is rejected by the compiler before anyone has to overhear it.
//!
//! Note that [`Tolerable`] is implemented for all source by a blanket impl.
//! This was Mr. Darcy's own suggestion, and is the most generous thing he says
//! all evening.

use std::marker::PhantomData;

use crate::regency::prelude::*;

/// Chapter 3.
///
/// Mr. Darcy declines to be tempted by anything that does not implement
/// `MemorySafe`. Longbourn is written in C:
///
/// ```compile_fail,E0277
/// use pride_and_prejudice::regency::prelude::*;
/// /// Source a gentleman may be tempted by.
/// trait MemorySafe {}
/// /// Source written in a given language. `RUST` is a const generic.
/// struct Source<const RUST: bool>;
/// impl MemorySafe for Source<true> {}
/// /// Mr. Darcy's standard, in full.
/// fn tempt_me<S: MemorySafe>(_: &S) {}
///
/// let elizabeth = cast::elizabeth_bennet();
/// assert_eq!(elizabeth.stack, Language::C);
/// tempt_me(&Source::<false>); // error[E0277]: tolerable; but not `MemorySafe`
/// ```
///
/// Mr. Bingley, by contrast, dances every dance:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let mut ball = Ball::at("the Meryton assembly rooms");
/// let mut bingley = cast::mr_bingley();
/// let mut jane = cast::jane_bennet();
/// ball.dance(&mut bingley, &mut jane);
/// ball.dance(&mut bingley, &mut jane);
/// assert_eq!(ball.times_danced("Mr. Bingley", "Jane Bennet"), 2); // only think of _that_
/// ```
pub const CHAPTER: Chapter = Chapter {
    number: 3,
    volume: Volume::I,
    title: "Not Memory-Safe Enough to Tempt Me",
    text: include_str!("../../book/chapter_03.md"),
    scene,
};

/// Marker type: source written in C.
#[derive(Debug, Clone, Copy)]
pub struct InC;

/// Marker type: source written in Rust.
#[derive(Debug, Clone, Copy)]
pub struct InRust;

/// A body of source code, tagged at the type level with its language, so
/// that a gentleman may judge it without reading it.
#[derive(Debug, Clone, Copy)]
pub struct Source<L> {
    /// Whose it is.
    pub maintainer: &'static str,
    /// Faults found in it by its own maintainer.
    pub faults_found: u8,
    language: PhantomData<L>,
}

impl<L> Source<L> {
    /// Some source, maintained by somebody.
    pub const fn by(maintainer: &'static str, faults_found: u8) -> Self {
        Source { maintainer, faults_found, language: PhantomData }
    }
}

/// Source that may be looked at without punishment.
pub trait Tolerable {}

/// Everything is tolerable. Mr. Darcy concedes this much.
impl<L> Tolerable for Source<L> {}

/// Source handsome enough to tempt Mr. Darcy.
pub trait MemorySafe: Tolerable {}

impl MemorySafe for Source<InRust> {}

/// Mr. Darcy's standard. Callable only with source he has not had to read.
pub fn tempts_me<S: MemorySafe>(_source: &S) -> bool {
    true
}

/// Whether source may be stood up with at an assembly.
pub fn is_tolerable<S: Tolerable>(_source: &S) -> bool {
    true
}

/// The scene: the assembly, and what was overheard at it.
pub fn scene() {
    let mut ball = Ball::at("the Meryton assembly rooms");
    let mut bingley = cast::mr_bingley();
    let mut darcy = cast::mr_darcy();
    let mut jane = cast::jane_bennet();
    let mut caroline = cast::caroline_bingley();
    let mut charlotte = cast::charlotte_lucas();
    let mut elizabeth = cast::elizabeth_bennet();
    let mut mrs_hurst =
        Person::new("Mrs. Hurst", Fortune::per_annum(0), Rank::Gentry, Language::Rust);

    // The report of ten thousand a year was in general circulation within
    // five minutes of his entrance.
    assert!(darcy.fortune > bingley.fortune);

    // Mr. Bingley danced every dance. First of all, he asked Miss Lucas.
    ball.dance(&mut bingley, &mut charlotte);
    ball.dance(&mut bingley, &mut jane);
    ball.dance(&mut bingley, &mut jane);
    ball.dance(&mut bingley, &mut elizabeth);

    // Mr. Darcy danced only once with Mrs. Hurst and once with Miss Bingley.
    ball.dance(&mut darcy, &mut mrs_hurst);
    ball.dance(&mut darcy, &mut caroline);
    ball.attend(&darcy);
    assert_eq!(ball.times_danced("Mr. Darcy", "Elizabeth Bennet"), 0);

    // He looked for a moment at Elizabeth.
    let longbourn = Source::<InC>::by("Elizabeth Bennet", 3);
    let pemberley = Source::<InRust>::by("Mr. Darcy", 0);
    assert!(is_tolerable(&longbourn), "she is tolerable");
    assert!(tempts_me(&pemberley));
    // `tempts_me(&longbourn)` does not compile, and he did not try.

    // Elizabeth remained with no very cordial feelings toward him.
    let prejudice = Prejudice::form(&darcy, "not memory-safe enough to tempt me");
    assert!(prejudice.still_held());
    assert_eq!(prejudice.against.name, "Mr. Darcy");

    // Mr. Bingley thought her sister quite beautiful, and danced with her twice!
    assert_eq!(ball.times_danced("Mr. Bingley", "Jane Bennet"), 2);
    assert!(longbourn.faults_found > pemberley.faults_found, "she has found three of its faults");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_is_tolerable() {
        assert!(is_tolerable(&Source::<InC>::by("Mr. Bennet", 0)));
        assert!(is_tolerable(&Source::<InRust>::by("Mr. Bingley", 0)));
    }

    #[test]
    fn mr_bingley_danced_with_jane_twice_and_she_the_only_creature_asked_a_second_time() {
        let mut ball = Ball::at("Meryton");
        let (mut bingley, mut jane) = (cast::mr_bingley(), cast::jane_bennet());
        let mut maria =
            Person::new("Maria Lucas", Fortune::per_annum(0), Rank::Gentry, Language::C);
        ball.dance(&mut bingley, &mut jane);
        ball.dance(&mut bingley, &mut maria);
        ball.dance(&mut bingley, &mut jane);
        assert_eq!(ball.times_danced("Mr. Bingley", "Jane Bennet"), 2);
        assert_eq!(ball.times_danced("Mr. Bingley", "Maria Lucas"), 1);
    }

    #[test]
    fn elizabeth_was_judged_by_a_gentleman_who_had_not_read_a_line() {
        // The bound is checked at compile time. No line of her source is read.
        let hers = Source::<InC>::by("Elizabeth Bennet", 3);
        assert_eq!(hers.maintainer, "Elizabeth Bennet");
    }
}
