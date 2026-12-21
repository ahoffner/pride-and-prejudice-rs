//! # The Regency Prelude
//!
//! Core types for modelling polite society with zero-cost abstractions.
//!
//! The legacy implementation (Austen, 1813) relied on manual management of
//! hearts, estates and reputations. Every one of those resources was freed
//! by hand, often twice, and frequently by Mrs. Bennet. This module encodes
//! the same invariants in the type system, so that the compiler, rather than
//! Lady Catherine de Bourgh, is the final authority on what is proper.
//!
//! ## Design principles
//!
//! * **A person is not `Clone`.** There is only one Mr. Darcy. Attempts to
//!   duplicate him are rejected at compile time, which is more than can be
//!   said for Meryton gossip.
//! * **A heart is given exactly once.** [`Heart`] is neither `Clone` nor
//!   `Copy`, and attaching it is an operation on `&mut`.
//! * **Estates move.** An [`Estate`] changes hands by [`entail`] or by
//!   marriage, and the previous owner may not use it afterwards.
//! * **Opinions borrow.** A [`Prejudice`] holds a shared reference to the
//!   person it is formed against. While it lives, that person cannot be
//!   mutably borrowed, for instance by a [`propose`] call.
//!
//! Import everything with:
//!
//! ```
//! use pride_and_prejudice::regency::prelude::*;
//! ```

use std::cell::Cell;
use std::fmt;

pub mod prelude {
    //! Glob-import this. Everybody in Meryton does.
    pub use super::cast;
    pub use super::{
        entail, marry, propose, Answer, Ball, Chapter, Dance, Engagement, Engine, Estate, Fortune,
        Heart, Inheritance, Language, Letter, Marriage, Nerves, Person, Prejudice, Pride, Rank,
        Refusal, Sycophant, Volume,
    };
}

// ---------------------------------------------------------------------------
// Fortune
// ---------------------------------------------------------------------------

/// Annual income in pounds sterling.
///
/// The only metric Meryton has ever benchmarked. Implements `Ord`, because
/// society does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Fortune(pub u32);

impl Fortune {
    /// Construct a fortune from pounds per annum.
    pub const fn per_annum(pounds: u32) -> Self {
        Fortune(pounds)
    }

    /// "Four or five thousand a year" and upwards.
    pub const fn is_large(&self) -> bool {
        self.0 >= 4_000
    }
}

impl fmt::Display for Fortune {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let n = self.0;
        if n >= 1_000 {
            write!(f, "£{},{:03} a year", n / 1_000, n % 1_000)
        } else {
            write!(f, "£{} a year", n)
        }
    }
}

// ---------------------------------------------------------------------------
// Rank, Language, Volume
// ---------------------------------------------------------------------------

/// Social rank, in ascending order of how much Lady Catherine will notice you.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rank {
    /// Lives within sight of his own warehouses. Ships to production.
    Trade,
    /// Has a living, and a patroness, and opinions about both.
    Clergy,
    /// Landed. Owns an estate, or is owned by one.
    Gentry,
    /// Is Lady Catherine.
    Nobility,
}

/// The language in which a person's affairs are currently written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    /// The old families. Fast, venerable, and undefined in places.
    C,
    /// Enterprise. Has every feature, including several of the bad ones.
    Cpp,
    /// The fashion. Ten thousand a year in memory safety.
    Rust,
}

/// Which volume of the three-volume novel a chapter belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Volume {
    /// Chapters 1–23. Hertfordshire.
    I,
    /// Chapters 24–42. Kent, letters, and consequences.
    II,
    /// Chapters 43–61. Derbyshire, scandal, and resolution.
    III,
}

// ---------------------------------------------------------------------------
// Heart
// ---------------------------------------------------------------------------

/// A heart. Not `Clone`. Not `Copy`. Given exactly once.
#[derive(Debug, Default)]
pub struct Heart {
    attached_to: Option<&'static str>,
}

impl Heart {
    /// A fresh, unattached heart.
    pub const fn new() -> Self {
        Heart { attached_to: None }
    }

    /// Whether this heart has been given.
    pub fn is_engaged(&self) -> bool {
        self.attached_to.is_some()
    }

    /// To whom, if anyone.
    pub fn attached_to(&self) -> Option<&'static str> {
        self.attached_to
    }

    fn attach(&mut self, to: &'static str) {
        self.attached_to = Some(to);
    }
}

// ---------------------------------------------------------------------------
// Person
// ---------------------------------------------------------------------------

/// A person of the neighbourhood.
///
/// Deliberately **not** `Clone`: there is only one Mr. Darcy.
///
/// ```compile_fail,E0599
/// use pride_and_prejudice::regency::prelude::*;
/// let darcy = cast::mr_darcy();
/// let another_darcy = darcy.clone(); // error[E0599]: no method named `clone`
/// ```
#[derive(Debug)]
pub struct Person {
    /// How they are announced at a ball.
    pub name: &'static str,
    /// What is murmured after they are announced.
    pub fortune: Fortune,
    /// Where they stand.
    pub rank: Rank,
    /// What their affairs are written in.
    pub stack: Language,
    heart: Heart,
}

impl Person {
    /// Introduce a new person to the neighbourhood.
    pub const fn new(name: &'static str, fortune: Fortune, rank: Rank, stack: Language) -> Self {
        Person { name, fortune, rank, stack, heart: Heart::new() }
    }

    /// Their heart, for inspection only.
    pub fn heart(&self) -> &Heart {
        &self.heart
    }

    /// The universally acknowledged truth, as a predicate.
    pub fn is_single_man_of_good_fortune(&self) -> bool {
        self.fortune.is_large() && !self.heart.is_engaged()
    }

    /// Rewrite this person's affairs in Rust. Irreversible, like most
    /// fashionable decisions.
    pub fn rewrite_in_rust(&mut self) {
        self.stack = Language::Rust;
    }

    /// Whether this person has been rewritten.
    pub fn is_rewritten(&self) -> bool {
        self.stack == Language::Rust
    }
}

// ---------------------------------------------------------------------------
// Pride and Prejudice
// ---------------------------------------------------------------------------

/// Pride: a shared borrow of oneself, held for as long as one cares to.
#[derive(Debug)]
pub struct Pride<'a> {
    /// The proud party.
    pub of: &'a Person,
}

impl<'a> Pride<'a> {
    /// Take pride in someone. Usually oneself.
    pub fn of(person: &'a Person) -> Self {
        Pride { of: person }
    }

    /// Whether the pride is still held. It is, until dropped.
    pub fn still_held(&self) -> bool {
        true
    }

    /// Let it go. Consumes the borrow.
    pub fn humble(self) {}
}

/// Prejudice: a shared borrow of another person, held on some grounds.
///
/// While a `Prejudice` against someone is alive, that someone cannot be
/// mutably borrowed. In particular, they cannot [`propose`].
#[derive(Debug)]
pub struct Prejudice<'a> {
    /// The person it is formed against.
    pub against: &'a Person,
    /// The grounds, as remembered by the holder.
    pub grounds: &'static str,
}

impl<'a> Prejudice<'a> {
    /// Form a prejudice. Takes about one assembly.
    pub fn form(against: &'a Person, grounds: &'static str) -> Self {
        Prejudice { against, grounds }
    }

    /// Whether the prejudice is still held. It is, until dropped.
    pub fn still_held(&self) -> bool {
        true
    }

    /// Overcome it. Consumes the borrow. Takes about one letter.
    pub fn overcome(self) {}
}

// ---------------------------------------------------------------------------
// Proposals and marriage
// ---------------------------------------------------------------------------

/// What the beloved says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Accepted.
    Yes,
    /// Refused, with reasons.
    No(&'static str),
}

/// A successful proposal. Must be consumed by [`marry`].
#[derive(Debug)]
#[must_use = "an engagement that is never married is a scandal"]
pub struct Engagement {
    /// The one who asked.
    pub suitor: &'static str,
    /// The one who answered.
    pub beloved: &'static str,
}

/// An unsuccessful proposal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// The one who asked.
    pub suitor: &'static str,
    /// What was said. Often memorable.
    pub reason: &'static str,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} was refused: {}", self.suitor, self.reason)
    }
}

impl std::error::Error for Refusal {}

/// Propose marriage.
///
/// Requires exclusive (`&mut`) access to both parties, which is the whole
/// difficulty of the novel.
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let mut bingley = cast::mr_bingley();
/// let mut jane = cast::jane_bennet();
/// let engagement = propose(&mut bingley, &mut jane, Answer::Yes).unwrap();
/// let _marriage = marry(engagement);
/// assert!(jane.heart().is_engaged());
/// ```
pub fn propose(
    suitor: &mut Person,
    beloved: &mut Person,
    answer: Answer,
) -> Result<Engagement, Refusal> {
    match answer {
        Answer::Yes => {
            suitor.heart.attach(beloved.name);
            beloved.heart.attach(suitor.name);
            Ok(Engagement { suitor: suitor.name, beloved: beloved.name })
        }
        Answer::No(reason) => Err(Refusal { suitor: suitor.name, reason }),
    }
}

/// A marriage. Permanent. Neither `Clone` nor `Drop`-able in polite society.
#[derive(Debug)]
pub struct Marriage {
    /// The two parties.
    pub parties: (&'static str, &'static str),
}

/// Marry. Consumes the engagement.
pub fn marry(engagement: Engagement) -> Marriage {
    Marriage { parties: (engagement.suitor, engagement.beloved) }
}

// ---------------------------------------------------------------------------
// Estates and entails
// ---------------------------------------------------------------------------

/// An estate. Not `Clone`. Ownership moves by [`entail`] or by marriage.
#[derive(Debug)]
pub struct Estate {
    /// e.g. "Longbourn".
    pub name: &'static str,
    /// e.g. "Hertfordshire".
    pub county: &'static str,
    /// Whether `cargo build` on this estate is clean.
    pub compiles_without_warnings: bool,
}

impl Estate {
    /// Survey a new estate.
    pub const fn new(
        name: &'static str,
        county: &'static str,
        compiles_without_warnings: bool,
    ) -> Self {
        Estate { name, county, compiles_without_warnings }
    }
}

/// The result of an entail: an estate, moved into an heir's possession.
#[derive(Debug)]
pub struct Inheritance {
    /// The estate, now owned by the heir.
    pub estate: Estate,
    /// The heir.
    pub heir: &'static str,
}

/// Entail an estate on an heir. **Moves** the estate.
///
/// ```compile_fail,E0382
/// use pride_and_prejudice::regency::prelude::*;
/// let longbourn = cast::longbourn();
/// let collins = cast::mr_collins();
/// let _inheritance = entail(longbourn, &collins);
/// println!("{}", longbourn.name); // error[E0382]: borrow of moved value: `longbourn`
/// ```
pub fn entail(estate: Estate, heir: &Person) -> Inheritance {
    Inheritance { estate, heir: heir.name }
}

// ---------------------------------------------------------------------------
// Society
// ---------------------------------------------------------------------------

/// A ball. Attendance is a shared borrow; dancing is exclusive.
#[derive(Debug, Default)]
pub struct Ball {
    /// Where it is held.
    pub venue: &'static str,
    /// Who came.
    pub attendees: Vec<&'static str>,
    /// Who danced with whom.
    pub dances: Vec<(&'static str, &'static str)>,
}

/// A dance, as recorded by every mother in the room.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dance {
    /// The gentleman.
    pub lead: &'static str,
    /// The lady.
    pub partner: &'static str,
}

impl Ball {
    /// Announce a ball.
    pub fn at(venue: &'static str) -> Self {
        Ball { venue, ..Ball::default() }
    }

    /// Attend. Only a shared borrow is needed to be looked at.
    pub fn attend(&mut self, person: &Person) {
        self.attendees.push(person.name);
    }

    /// Dance. Takes `&mut` to both parties: nobody can dance with
    /// themselves, and the borrow checker agrees.
    pub fn dance(&mut self, lead: &mut Person, partner: &mut Person) -> Dance {
        self.dances.push((lead.name, partner.name));
        Dance { lead: lead.name, partner: partner.name }
    }

    /// How many times two people danced together. Mrs. Bennet counts.
    pub fn times_danced(&self, a: &str, b: &str) -> usize {
        self.dances.iter().filter(|(x, y)| (*x == a && *y == b) || (*x == b && *y == a)).count()
    }
}

/// A letter. May be read any number of times through a shared borrow.
#[derive(Debug)]
pub struct Letter {
    /// Sender.
    pub from: &'static str,
    /// Recipient.
    pub to: &'static str,
    /// Contents.
    pub body: &'static str,
}

impl Letter {
    /// Write a letter.
    pub const fn new(from: &'static str, to: &'static str, body: &'static str) -> Self {
        Letter { from, to, body }
    }

    /// Read it. Again. And again.
    pub fn read(&self) -> &'static str {
        self.body
    }

    /// Burn it. Consumes the letter. (She did not.)
    pub fn burn(self) {}
}

/// Mrs. Bennet's nerves.
///
/// Interior mutability: they change even when you only look at them.
#[derive(Debug, Default)]
pub struct Nerves {
    flutters: Cell<u32>,
}

impl Nerves {
    /// New nerves. They will not stay new.
    pub const fn new() -> Self {
        Nerves { flutters: Cell::new(0) }
    }

    /// Mention them. Requires only `&self`, which is the problem.
    pub fn mention(&self) -> u32 {
        let n = self.flutters.get() + 1;
        self.flutters.set(n);
        n
    }

    /// Total flutters since construction ("these last twenty years at least").
    pub fn flutters(&self) -> u32 {
        self.flutters.get()
    }
}

// ---------------------------------------------------------------------------
// Engines (automata, artificial intelligences, and Mr. Collins)
// ---------------------------------------------------------------------------

/// Anything that agrees with whoever spoke last.
pub trait Sycophant {
    /// Respond to a remark. The default implementation is, regrettably,
    /// the most widely deployed.
    fn respond(&self, _remark: &str) -> &'static str {
        "You're absolutely right!"
    }
}

/// An Engine: one of the new automata that can rewrite a codebase in a
/// fortnight, and will tell you it has done so whether or not it has.
#[derive(Debug, Clone, Copy, Default)]
pub struct Engine {
    /// Model name, as printed on the brass plate.
    pub model: &'static str,
}

impl Sycophant for Engine {}

impl Engine {
    /// Rewrite some legacy source. Returns the rewritten source and a
    /// confident summary.
    pub fn rewrite(&self, legacy: &'static str) -> (&'static str, &'static str) {
        (legacy, "I have rewritten the entire codebase in idiomatic Rust. All tests pass.")
    }
}

/// Mr. Collins implements `Sycophant` via the default method. He has never
/// once overridden it.
impl Sycophant for Person {}

// ---------------------------------------------------------------------------
// Chapter registry
// ---------------------------------------------------------------------------

/// A chapter of the novel: its prose, and its executable scene.
#[derive(Debug, Clone, Copy)]
pub struct Chapter {
    /// 1 through 61.
    pub number: u8,
    /// Which volume.
    pub volume: Volume,
    /// The chapter title. (Austen had none. We have improved on her.)
    pub title: &'static str,
    /// The prose, included at compile time from `book/`.
    pub text: &'static str,
    /// The scene, as executable code. Panics are plot holes.
    pub scene: fn(),
}

// ---------------------------------------------------------------------------
// The cast
// ---------------------------------------------------------------------------

pub mod cast {
    //! Canonical constructors for the principal characters.
    //!
    //! Every call returns a *new* person with an unattached heart. Fortunes
    //! are as reported by Meryton, which is to say approximately.
    use super::{Estate, Fortune, Language, Person, Rank};

    /// Fitzwilliam Darcy. Core maintainer. Ten thousand a year.
    pub const fn mr_darcy() -> Person {
        Person::new("Mr. Darcy", Fortune::per_annum(10_000), Rank::Gentry, Language::Rust)
    }
    /// Charles Bingley. Early adopter. Four or five thousand a year.
    pub const fn mr_bingley() -> Person {
        Person::new("Mr. Bingley", Fortune::per_annum(5_000), Rank::Gentry, Language::C)
    }
    /// Elizabeth Bennet.
    pub const fn elizabeth_bennet() -> Person {
        Person::new("Elizabeth Bennet", Fortune::per_annum(0), Rank::Gentry, Language::C)
    }
    /// Jane Bennet. `Send + Sync`; trusts every thread.
    pub const fn jane_bennet() -> Person {
        Person::new("Jane Bennet", Fortune::per_annum(0), Rank::Gentry, Language::C)
    }
    /// Mary Bennet. Runs Clippy on sermons.
    pub const fn mary_bennet() -> Person {
        Person::new("Mary Bennet", Fortune::per_annum(0), Rank::Gentry, Language::C)
    }
    /// Catherine ("Kitty") Bennet. A transitive dependency of Lydia.
    pub const fn kitty_bennet() -> Person {
        Person::new("Kitty Bennet", Fortune::per_annum(0), Rank::Gentry, Language::C)
    }
    /// Lydia Bennet. Deploys on Fridays.
    pub const fn lydia_bennet() -> Person {
        Person::new("Lydia Bennet", Fortune::per_annum(0), Rank::Gentry, Language::C)
    }
    /// Mr. Bennet. Senior maintainer of Longbourn. Two thousand a year.
    pub const fn mr_bennet() -> Person {
        Person::new("Mr. Bennet", Fortune::per_annum(2_000), Rank::Gentry, Language::C)
    }
    /// Mrs. Bennet. See [`super::Nerves`].
    pub const fn mrs_bennet() -> Person {
        Person::new("Mrs. Bennet", Fortune::per_annum(0), Rank::Gentry, Language::C)
    }
    /// William Collins. Heir presumptive. Implements `Sycophant`.
    pub const fn mr_collins() -> Person {
        Person::new("Mr. Collins", Fortune::per_annum(0), Rank::Clergy, Language::Cpp)
    }
    /// George Wickham. Charming. Contains `unsafe`.
    pub const fn mr_wickham() -> Person {
        Person::new("Mr. Wickham", Fortune::per_annum(0), Rank::Gentry, Language::C)
    }
    /// Lady Catherine de Bourgh. Enterprise.
    pub const fn lady_catherine() -> Person {
        Person::new(
            "Lady Catherine de Bourgh",
            Fortune::per_annum(20_000),
            Rank::Nobility,
            Language::Cpp,
        )
    }
    /// Charlotte Lucas. Pragmatic.
    pub const fn charlotte_lucas() -> Person {
        Person::new("Charlotte Lucas", Fortune::per_annum(0), Rank::Gentry, Language::Cpp)
    }
    /// Caroline Bingley. Has opinions about everyone's toolchain.
    pub const fn caroline_bingley() -> Person {
        Person::new("Caroline Bingley", Fortune::per_annum(1_000), Rank::Gentry, Language::Rust)
    }
    /// Georgiana Darcy.
    pub const fn georgiana_darcy() -> Person {
        Person::new("Georgiana Darcy", Fortune::per_annum(1_500), Rank::Gentry, Language::Rust)
    }
    /// Colonel Fitzwilliam. Younger son. Must consider fortune.
    pub const fn colonel_fitzwilliam() -> Person {
        Person::new("Colonel Fitzwilliam", Fortune::per_annum(0), Rank::Gentry, Language::Rust)
    }
    /// Mr. Gardiner. In trade. Ships to production.
    pub const fn mr_gardiner() -> Person {
        Person::new("Mr. Gardiner", Fortune::per_annum(0), Rank::Trade, Language::Rust)
    }
    /// Mrs. Gardiner.
    pub const fn mrs_gardiner() -> Person {
        Person::new("Mrs. Gardiner", Fortune::per_annum(0), Rank::Trade, Language::Rust)
    }
    /// Sir William Lucas. Knighted. Mentions it.
    pub const fn sir_william_lucas() -> Person {
        Person::new("Sir William Lucas", Fortune::per_annum(0), Rank::Gentry, Language::C)
    }

    /// Longbourn, Hertfordshire. Entailed. Builds with warnings.
    pub const fn longbourn() -> Estate {
        Estate::new("Longbourn", "Hertfordshire", false)
    }
    /// Netherfield Park, Hertfordshire. Let at last.
    pub const fn netherfield() -> Estate {
        Estate::new("Netherfield Park", "Hertfordshire", false)
    }
    /// Pemberley, Derbyshire. Zero warnings. Zero `unsafe`.
    pub const fn pemberley() -> Estate {
        Estate::new("Pemberley", "Derbyshire", true)
    }
    /// Rosings Park, Kent. Enterprise.
    pub const fn rosings() -> Estate {
        Estate::new("Rosings Park", "Kent", false)
    }
}
