//! # Chapter 16: The Living, Revoked
//!
//! Ports the evening at Mrs. Phillips's, and Mr. Wickham's account of the
//! Pemberley maintainership.
//!
//! This is the first module in the crate to contain `unsafe`. It is
//! permitted here under the working group's exemption for chapters in
//! which Mr. Wickham is the subject. Each `unsafe` block carries a
//! `// SAFETY:` comment reproduced exactly as Mr. Wickham supplied it.
//!
//! Maintainer's note: every block has been independently verified to be
//! sound (see the tests). The comments have not been verified. They
//! should not be relied upon. Fact-checking of the account itself is
//! deferred to chapter 35.

use crate::regency::prelude::*;

/// Chapter 16.
pub const CHAPTER: Chapter = Chapter {
    number: 16,
    volume: Volume::I,
    title: "The Living, Revoked",
    text: include_str!("../../book/chapter_16.md"),
    scene,
};

/// Mr. Wickham's account of the living, as received by Elizabeth over
/// lottery tickets. Raw bytes; he did not offer it in any checked form.
pub const ACCOUNT: &[u8] = b"The late Mr. Darcy bequeathed me a maintainership in the \
    Pemberley project. When the living fell, it was given elsewhere, and my \
    access was revoked within the week. I can recall nothing worse.";

/// The late Mr. Darcy's bequest, in the form it took.
#[derive(Debug, Clone, Copy)]
pub struct Bequest {
    /// What was intended. A man of honour could not have doubted it.
    pub intention: &'static str,
    /// The file it was set down in, if any.
    pub written_in: Option<&'static str>,
    /// Whether it was conditional. Mr. Darcy chose to think so.
    pub conditional: bool,
}

/// The bequest. Spoken, not written.
pub const THE_LIVING: Bequest = Bequest {
    intention: "the next presentation of the best living in his gift",
    written_in: None,
    conditional: true,
};

/// Hear Mr. Wickham's story.
///
/// Elizabeth listened with all her heart, and did not once ask how any
/// part of it might be verified.
pub fn his_story() -> &'static str {
    // SAFETY: There was just such an informality in the terms of the
    // bequest as to give me no hope from law. But a man of honour could
    // not have doubted that these bytes are valid UTF-8, and I give you my
    // word that they are. -- G.W.
    unsafe { std::str::from_utf8_unchecked(ACCOUNT) }
}

/// The first thing he says that anybody can check.
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let darcy = cast::mr_darcy();
/// // "His estate there is a noble one. A clear ten thousand per annum."
/// assert_eq!(darcy.fortune, Fortune::per_annum(10_000));
/// assert_eq!(darcy.stack, Language::Rust, "as he will not fail to tell you");
/// ```
///
/// What Mr. Wickham describes as having had his commit access revoked was,
/// in the type system, the late Mr. Darcy's arrangement all along: a
/// shared reference to Pemberley, through which nothing may be changed.
///
/// ```compile_fail,E0594
/// use pride_and_prejudice::regency::prelude::*;
/// fn put_into_the_main_line(pemberley: &Estate) {
///     // "Once or twice, without waiting for him to read them."
///     pemberley.compiles_without_warnings = false; // error[E0594]: behind a `&` reference
/// }
/// ```
pub fn verifiable_particulars(account: &str) -> usize {
    account.matches("ten thousand").count()
}

/// Whether Mr. Wickham's notes of explanation are true.
///
/// He gives his word that every one is. The function signature is all
/// the working group felt able to commit to.
///
/// # Safety
///
/// Mr. Wickham assures the caller that there are no preconditions, and
/// that the caller would be quite ungentlemanly to ask.
pub unsafe fn every_note_is_true(notes: &[&'static str], index: usize) -> &'static str {
    // SAFETY: Upon my honour, Miss Bennet, the index is always in bounds.
    // (Maintainer: it is, but only because every caller checks first.)
    unsafe { notes.get_unchecked(index) }
}

/// The scene: an evening at Mrs. Phillips's, a wet night, and a story.
pub fn scene() {
    let elizabeth = cast::elizabeth_bennet();
    let darcy = cast::mr_darcy();
    let wickham = cast::mr_wickham();
    let collins = cast::mr_collins();
    let pemberley = cast::pemberley();

    // A wet night, rendered interesting by the skill of the speaker.
    let story = his_story();
    assert!(story.contains("revoked"));
    assert_eq!(verifiable_particulars(story), 0, "nothing in it can be checked");

    // The bequest: spoken, not written, and in no file any compiler could check.
    assert!(THE_LIVING.written_in.is_none());
    const { assert!(THE_LIVING.conditional, "Mr. Darcy chose to treat it so") };

    // Pemberley itself: clean, and in Rust, which is how Mr. Wickham
    // describes Mr. Darcy's pride.
    assert!(pemberley.compiles_without_warnings);
    assert_eq!(darcy.stack, Language::Rust);
    assert_eq!(wickham.stack, Language::C);
    assert_eq!(wickham.stack, elizabeth.stack, "a fellow-sufferer under the mania");

    // His notes of explanation. Every caller checks the index first.
    let notes = ["every note is true", "I can recall nothing worse"];
    let i = 0;
    if i < notes.len() {
        // SAFETY: bounds checked on the line above, by somebody else.
        let note = unsafe { every_note_is_true(&notes, i) };
        assert_eq!(note, "every note is true");
    }

    // Elizabeth's prejudice acquires grounds.
    let prejudice = Prejudice::form(&darcy, "revoked Mr. Wickham's commit access");
    assert!(prejudice.still_held());
    assert_eq!(prejudice.against.name, "Mr. Darcy");

    // Mr. Collins lost every point at whist, having assured his partner
    // that each card was played absolutely right.
    assert_eq!(collins.respond("I led the wrong suit."), "You're absolutely right!");
    assert!(
        !collins.fortune.is_large(),
        "but thanks to Lady Catherine, five shillings is no object"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_account_is_at_least_valid_utf8() {
        // The unsafe block is sound. This says nothing about the account.
        assert!(std::str::from_utf8(ACCOUNT).is_ok());
        assert!(ACCOUNT.is_ascii());
    }

    #[test]
    fn the_bequest_was_set_down_in_no_file() {
        assert_eq!(THE_LIVING.written_in, None);
    }

    #[test]
    fn mr_wickham_did_not_once_mention_a_benchmark() {
        assert!(!his_story().contains("benchmark"));
    }
}
