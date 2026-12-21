//! # Chapter 9: Four-and-Twenty Families
//!
//! Ports Mrs. Bennet's visit to Netherfield.
//!
//! Mrs. Bennet's position, that Jane is "a great deal too ill to be moved",
//! was found on investigation to be a statement about borrows rather than
//! about health. While Mr. Bingley's hopes hold a reference to Jane, she
//! cannot be moved out of Netherfield; this is now enforced by the compiler
//! (`E0505`), and Mr. Jones has been relieved of the duty.
//!
//! The size of the Longbourn neighbourhood is recorded as a constant
//! ([`FAMILIES_DINED_WITH`]). Its build times are not recorded, at Mrs.
//! Bennet's request.

use crate::regency::prelude::*;

/// Chapter 9.
///
/// Jane cannot be carried home while Mr. Bingley's hopes are borrowing her:
///
/// ```compile_fail,E0505
/// use pride_and_prejudice::regency::prelude::*;
/// fn carry_home(_patient: Person) {}
/// let jane = cast::jane_bennet();
/// let bingleys_hopes = &jane;
/// carry_home(jane); // error[E0505]: a great deal too ill to be moved
/// assert_eq!(bingleys_hopes.name, "Jane Bennet");
/// ```
///
/// Once the hopes are no longer used, she may be moved. Mrs. Bennet does not
/// propose to let that happen:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// fn carry_home(_patient: Person) {}
/// let jane = cast::jane_bennet();
/// let bingleys_hopes = &jane;
/// assert_eq!(bingleys_hopes.name, "Jane Bennet");
/// carry_home(jane); // fine: the hopes ended on the line above
/// ```
pub const CHAPTER: Chapter = Chapter {
    number: 9,
    volume: Volume::I,
    title: "Four-and-Twenty Families",
    text: include_str!("../../book/chapter_09.md"),
    scene,
};

/// "I know we dine with four-and-twenty families."
pub const FAMILIES_DINED_WITH: usize = 24;

/// Minutes Mr. Bingley would take to quit Netherfield, should he resolve to.
pub const MINUTES_TO_QUIT_NETHERFIELD: u32 = 5;

/// A house with guests in it. Guests are owned while they stay.
#[derive(Debug, Default)]
pub struct House {
    /// The house's name.
    pub name: &'static str,
    /// Those staying. Moved in; not lent.
    pub guests: Vec<Person>,
}

impl House {
    /// Receive a guest. The guest is moved in, and the household she came
    /// from may not use her until she is returned.
    pub fn receive(&mut self, guest: Person) {
        self.guests.push(guest);
    }

    /// Whether a given person is staying.
    pub fn is_staying(&self, name: &str) -> bool {
        self.guests.iter().any(|g| g.name == name)
    }
}

/// A day of the week, for the scheduling of balls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weekday {
    /// Any other day. Nothing delightful happens.
    Weekday,
    /// "Everything delightful is on a Friday."
    Friday,
}

/// The day Lydia would choose for the Netherfield ball.
pub fn lydias_choice_of_day() -> Weekday {
    Weekday::Friday
}

/// The scene: Mrs. Bennet forms her own judgement of Jane's situation.
pub fn scene() {
    let mut netherfield = House { name: "Netherfield Park", guests: Vec::new() };
    let jane = cast::jane_bennet();
    let nerves = Nerves::new();

    // She is a great deal too ill to be moved. Except, of course, in.
    netherfield.receive(jane);
    assert!(netherfield.is_staying("Jane Bennet"));

    // Mr. Bingley does everything in a hurry.
    let mut bingley = cast::mr_bingley();
    bingley.rewrite_in_rust();
    assert!(bingley.is_rewritten());
    const { assert!(MINUTES_TO_QUIT_NETHERFIELD < 60, "I should probably be off in five minutes") };

    // A confined and unvarying society. Mrs. Bennet is offended on its behalf.
    let neighbourhood: Vec<Language> = vec![Language::C; FAMILIES_DINED_WITH];
    assert!(neighbourhood.iter().all(|&l| l == Language::C));
    nerves.mention();

    // Charlotte, it must be owned, is very plain, and keeps her accounts in C++.
    assert_eq!(cast::charlotte_lucas().stack, Language::Cpp);

    // Lydia taxes Mr. Bingley with his promise.
    assert_eq!(lydias_choice_of_day(), Weekday::Friday);
    let ball = Ball::at(netherfield.name);
    assert!(ball.attendees.is_empty(), "you would not wish to be dancing when she is ill");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn we_dine_with_four_and_twenty_families() {
        assert_eq!(FAMILIES_DINED_WITH, 4 * 6);
    }

    #[test]
    fn lydia_deploys_on_fridays() {
        assert_ne!(lydias_choice_of_day(), Weekday::Weekday);
    }

    #[test]
    fn a_guest_moved_in_is_staying() {
        let mut house = House::default();
        house.receive(cast::elizabeth_bennet());
        assert!(house.is_staying("Elizabeth Bennet"));
        assert!(!house.is_staying("Mrs. Bennet"), "she ordered her carriage");
    }
}
