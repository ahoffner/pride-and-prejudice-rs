//! # Chapter 29: Dinner at Rosings, Enterprise Edition
//!
//! Ports the first dinner at Rosings Park.
//!
//! The legacy implementation allowed Lady Catherine to inquire into any
//! particular of any guest. We have preserved her ability to ask; we have
//! not preserved her ability to read the answer. A person's heart remains a
//! private field, and an attempt to inspect it from outside the `regency`
//! module is rejected with E0616, as Miss Bennet's age was.
//!
//! The table's habit of agreement is modelled in [`pass_down_the_table`].
//! Each stage of agreement strengthens the opinion it receives. Profiling
//! confirms that no stage adds any information.

use crate::regency::prelude::*;

/// Chapter 29.
pub const CHAPTER: Chapter = Chapter {
    number: 29,
    volume: Volume::II,
    title: "Dinner at Rosings, Enterprise Edition",
    text: include_str!("../../book/chapter_29.md"),
    scene,
};

/// An opinion delivered at Rosings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Opinion {
    /// What was said. Usually about a dish, or the weather, or a governess.
    pub on: &'static str,
    /// How decidedly it is held.
    pub strength: u32,
}

/// Pass an opinion of her ladyship's down the table.
///
/// Each guest agrees with whoever spoke last, and a little more warmly.
/// The opinion arrives at the bottom of the table rather stronger than it set
/// out, and otherwise unchanged.
pub fn pass_down_the_table(opinion: Opinion, table: &[&dyn Sycophant]) -> Opinion {
    table.iter().fold(opinion, |o, guest| {
        let _ = guest.respond(o.on);
        Opinion { strength: o.strength + 1, ..o }
    })
}

/// Lady Catherine's questions to Miss Bennet, asked at different times.
pub const QUESTIONS: [&str; 8] = [
    "how many sisters she had",
    "whether they were older or younger than herself",
    "whether any of them were likely to be married",
    "whether they were handsome",
    "where they had been educated",
    "what carriage her father kept",
    "in what his estate was written",
    "what had been her mother's maiden name",
];

/// Answer one of Lady Catherine's questions, very composedly.
///
/// Every question gets an answer except one. Elizabeth's age, like her heart,
/// is not a public field. Lady Catherine may look at what the type exposes:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let lizzy = cast::elizabeth_bennet();
/// assert_eq!(lizzy.stack, Language::C); // "and in C, I think"
/// assert!(!lizzy.fortune.is_large());
/// ```
///
/// She may not reach past it:
///
/// ```compile_fail,E0616
/// use pride_and_prejudice::regency::prelude::*;
/// let lizzy = cast::elizabeth_bennet();
/// let _ = lizzy.heart; // error[E0616]: field `heart` of struct `Person` is private
/// ```
pub fn answer_composedly(question: &str) -> Option<&'static str> {
    if question.contains("age") && !question.contains("carriage") {
        None // "your ladyship can hardly expect me to own it"
    } else {
        Some("very composedly")
    }
}

/// The scene: dinner, the drawing-room, quadrille, and tomorrow's weather.
pub fn scene() {
    let lady_catherine = cast::lady_catherine();
    let collins = cast::mr_collins();
    let sir_william = cast::sir_william_lucas();
    let rosings = cast::rosings();

    // The mere stateliness of money or rank, witnessed without trepidation.
    assert_eq!(lady_catherine.rank, Rank::Nobility);
    assert_eq!(lady_catherine.stack, Language::Cpp);
    assert!(!rosings.compiles_without_warnings, "it is always building");

    // Every dish is commended, first by him and then by Sir William.
    let verdict = Opinion { on: "the venison", strength: 10 };
    let at_the_bottom = pass_down_the_table(verdict, &[&collins, &sir_william]);
    assert_eq!(at_the_bottom.on, verdict.on, "no information was added");
    assert!(at_the_bottom.strength > verdict.strength, "rather stronger than it set out");

    // A variety of questions, especially to Elizabeth.
    for q in QUESTIONS {
        assert!(answer_composedly(q).is_some());
    }
    assert_eq!(answer_composedly("Pray, what is your age?"), None);

    // Quadrille. Her ladyship contradicts herself between two hands.
    assert_eq!(collins.respond("Spades are trumps."), "You're absolutely right!");
    assert_eq!(collins.respond("Spades are not trumps."), "You're absolutely right!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mr_collins_agrees_very_warmly_upon_both_occasions() {
        let collins = cast::mr_collins();
        assert_eq!(collins.respond("It will rain."), collins.respond("It will not rain."));
    }

    #[test]
    fn elizabeth_is_not_one_and_twenty() {
        assert!(answer_composedly("what is your age").is_none());
    }

    #[test]
    fn the_carriage_question_is_answered() {
        // "carriage" contains "age". Her ladyship's question is answered anyway.
        assert!(answer_composedly("what carriage her father kept").is_some());
    }

    #[test]
    fn an_engine_at_table_agrees_just_as_well() {
        let engine = Engine { model: "recommended by her ladyship" };
        let opinion = Opinion { on: "the weather tomorrow", strength: 1 };
        assert_eq!(pass_down_the_table(opinion, &[&engine]).strength, 2);
    }
}
