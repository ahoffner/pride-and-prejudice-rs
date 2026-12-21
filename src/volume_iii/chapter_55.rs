//! # Chapter 55: The First Clean Build at Longbourn
//!
//! Ports Mr. Bingley's proposal to Miss Bennet.
//!
//! This change failed for a twelvemonth (see Chapters 21–24) and passed in
//! a quarter of an hour, without a single warning. The diff is empty: the
//! only thing altered was the reviewer's opinion, which lives in another
//! crate. Mrs. Bennet's repeated efforts to clear the drawing-room are, on
//! inspection, a correct if indelicate implementation of the requirement
//! that `propose` hold exclusive access to both parties. Mr. Bennet has
//! raised a concern about the couple's error handling; it is noted below.

use crate::regency::prelude::*;

/// Chapter 55.
pub const CHAPTER: Chapter = Chapter {
    number: 55,
    volume: Volume::III,
    title: "The First Clean Build at Longbourn",
    text: include_str!("../../book/chapter_55.md"),
    scene,
};

/// Whether two tempers will ever resolve on anything.
///
/// Mr. Bennet's analysis: if each answers the other with the default
/// [`Sycophant::respond`], nothing will ever be resolved on.
pub fn will_resolve_on_anything<A: Sycophant, B: Sycophant>(a: &A, b: &B, question: &str) -> bool {
    a.respond(question) != b.respond(question)
}

/// How the new household will receive an Engine's report.
///
/// So easy that every servant will cheat them, and every Engine tell them
/// that all its tests pass, and be believed.
pub fn believed_at_netherfield(report: &str) -> bool {
    !report.is_empty()
}

/// The scene: a quarter of an hour by the hearth.
///
/// To propose, Mr. Bingley must hold `&mut` to himself and to Miss Bennet,
/// which requires that nobody else in the room be holding either of them.
/// Mrs. Bennet removes the obstacles one by one, and the change compiles
/// cleanly at last:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let mut bingley = cast::mr_bingley();
/// let mut jane = cast::jane_bennet();
///
/// {
///     let _kitty_looking = &jane; // "What do you keep winking at me for?"
/// } // "Come here, my love, I want to speak to you."
///
/// let engagement = propose(&mut bingley, &mut jane, Answer::Yes)
///     .expect("I am certainly the most fortunate creature that ever existed!");
/// let marriage = marry(engagement);
/// assert_eq!(marriage.parties, ("Mr. Bingley", "Jane Bennet"));
/// assert_eq!(jane.heart().attached_to(), Some("Mr. Bingley"));
/// ```
pub fn scene() {
    let mut bingley = cast::mr_bingley();
    let mut jane = cast::jane_bennet();
    let mr_bennet = cast::mr_bennet();
    let mary = cast::mary_bennet();
    let elizabeth = cast::elizabeth_bennet();
    let kitty = cast::kitty_bennet();
    let nerves = Nerves::new();

    // In ran Mrs. Bennet, her nerves altering three times between window and stairs.
    for _ in 0..3 {
        nerves.mention();
    }
    assert_eq!(nerves.flutters(), 3);

    // After tea: the drawing-room, and the obstacles in it.
    // While the room holds a shared borrow of either party, nobody may propose.
    let mut drawing_room: Vec<&Person> =
        vec![&jane, &bingley, &mr_bennet, &mary, &elizabeth, &kitty];
    // Mr. Bennet to the library, to watch Longbourn build; Mary to her instrument.
    drawing_room.retain(|p| p.name != "Mr. Bennet" && p.name != "Mary Bennet");
    assert_eq!(drawing_room.len(), 4, "two obstacles of the five being thus removed");
    // "Come here, my love." "Lizzy, my dear, I want to speak with you."
    drawing_room.retain(|p| p.name == "Jane Bennet" || p.name == "Mr. Bingley");
    assert_eq!(drawing_room.len(), 2, "we may as well leave them by themselves, you know");
    // Mrs. Bennet sits up stairs with Kitty; the room's last borrow ends here.

    // Standing together over the hearth. Not a single warning.
    let engagement = propose(&mut bingley, &mut jane, Answer::Yes)
        .expect("'Tis too much! by far too much. I do not deserve it.");
    assert_eq!(jane.heart().attached_to(), Some("Mr. Bingley"));
    assert_eq!(bingley.heart().attached_to(), Some("Jane Bennet"));
    let marriage = marry(engagement);
    assert_eq!(marriage.parties.1, "Jane Bennet");

    // "You are each of you so complying, that nothing will ever be resolved on."
    assert!(!will_resolve_on_anything(&jane, &bingley, "Where shall we live?"));
    assert_eq!(jane.respond("Shall we dine at six?"), "You're absolutely right!");

    // "...so easy that every Engine will tell you all its tests pass, and be believed."
    let (_, report) = Engine { model: "Netherfield steward" }.rewrite("the household accounts");
    assert!(report.contains("All tests pass"));
    assert!(believed_at_netherfield(report));

    // "Why, he has four or five thousand a year, and very likely more."
    assert!(bingley.fortune.is_large());
    assert!(bingley.fortune > mr_bennet.fortune);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn i_am_certainly_the_most_fortunate_creature_that_ever_existed() {
        let mut bingley = cast::mr_bingley();
        let mut jane = cast::jane_bennet();
        let engagement = propose(&mut bingley, &mut jane, Answer::Yes);
        assert!(engagement.is_ok());
        let _ = marry(engagement.unwrap_or_else(|r| panic!("{r}")));
    }

    #[test]
    fn nothing_will_ever_be_resolved_on() {
        let jane = cast::jane_bennet();
        let bingley = cast::mr_bingley();
        assert!(!will_resolve_on_anything(&jane, &bingley, "anything at all"));
    }

    #[test]
    fn every_engine_will_be_believed() {
        let (_, report) = Engine::default().rewrite("");
        assert!(believed_at_netherfield(report));
    }

    #[test]
    fn elizabeth_may_meet_with_another_mr_collins_in_time() {
        let collins = cast::mr_collins();
        let engine = Engine::default();
        // The difference is not easily detected.
        assert_eq!(collins.respond("Lizzy"), engine.respond("Lizzy"));
    }
}
