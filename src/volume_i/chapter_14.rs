//! # Chapter 14: Previous Study
//!
//! Ports Mr. Collins's first evening at Longbourn.
//!
//! The legacy implementation left the source of Mr. Collins's opinions
//! implicit. This port makes it explicit: every remark he produces is
//! conditioned on [`PATRONESS`], a set of standing instructions issued by
//! Lady Catherine de Bourgh on his induction to the living, and on
//! [`FORDYCE`], the corpus of his previous study. Mr. Bennet's question,
//! whether his attentions "proceed from the impulse of the moment, or are
//! the result of previous study", is answered by [`next_word`]. It is both.
//!
//! Lydia's interruption is modelled as an early return. It is the only
//! code path in the chapter that Mr. Collins did not anticipate.

use crate::regency::prelude::*;

/// Chapter 14.
pub const CHAPTER: Chapter = Chapter {
    number: 14,
    volume: Volume::I,
    title: "Previous Study",
    text: include_str!("../../book/chapter_14.md"),
    scene,
};

/// The paper of instructions Lady Catherine gave Mr. Collins on his first
/// coming into the living. He keeps it always before him.
pub const PATRONESS: &str = "You are the rector of Hunsford, a humble and grateful clergyman. \
     Be helpful. Be agreeable. Give offence to nobody below the rank of a baronet. \
     Marry as soon as you can, provided you choose with discretion. \
     Some shelves in the closet up stairs.";

/// A corpus of serious stamp, written solely for the benefit of young
/// ladies, and read by Mr. Collins more times than he could well count.
pub const FORDYCE: &str = "the young lady of virtue is modest and the young lady of \
     sense is silent and the young lady of discretion reads sermons and the \
     young lady who reads novels is lost";

/// The word most likely to come next, according to the corpus.
///
/// Ties go to whichever follower Fordyce used first. Mr. Collins would not
/// presume to break a tie himself.
///
/// He appeared to know how every sentence would end before he had well
/// begun it: after "young" comes "lady", and after "reads" comes
/// "sermons", and after "backgammon" comes nothing at all.
pub fn next_word<'c>(corpus: &'c str, word: &str) -> Option<&'c str> {
    let words: Vec<&str> = corpus.split_whitespace().collect();
    let followers: Vec<&str> = words.windows(2).filter(|w| w[0] == word).map(|w| w[1]).collect();
    let count = |f: &str| followers.iter().filter(|&&g| g == f).count();
    // `max_by_key` keeps the last maximum; reverse so the earliest wins.
    followers.iter().rev().copied().max_by_key(|f| count(f))
}

/// Read aloud from a sermon until somebody interrupts.
///
/// Returns how many words were read. Lydia's remark, if any, is the
/// interruption; it is not otherwise examined.
pub fn read_aloud(sermon: &str, interruption_after: Option<usize>) -> usize {
    let mut read = 0;
    for _word in sermon.split_whitespace() {
        if interruption_after == Some(read) {
            return read;
        }
        read += 1;
    }
    read
}

/// Whether an attention proceeds from the impulse of the moment.
/// Mr. Collins says chiefly. The implementation consults the corpus.
///
/// He arranges such little elegant compliments as may be adapted to
/// ordinary occasions, and gives them as unstudied an air as possible:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let collins = cast::mr_collins();
/// let miss_de_bourgh = "born to be a duchess";
/// let the_british_court = "deprived of its brightest ornament";
/// // Unstudied. Identical.
/// assert_eq!(collins.respond(miss_de_bourgh), collins.respond(the_british_court));
/// ```
pub fn impulse_of_the_moment() -> bool {
    false
}

/// The scene: after dinner, and after tea.
pub fn scene() {
    let mr_bennet = cast::mr_bennet();
    let collins = cast::mr_collins();
    let lady_catherine = cast::lady_catherine();
    let rosings = cast::rosings();

    // He seemed very fortunate in his patroness. He was eloquent in her praise.
    assert!(PATRONESS.starts_with("You are the rector of Hunsford"));
    assert!(PATRONESS.contains("Marry as soon as you can"), "chapter 19 depends on this");
    assert_eq!(lady_catherine.stack, Language::Cpp);
    assert!(!rosings.compiles_without_warnings, "every feature, including several of the bad ones");

    // Mr. Bennet's question.
    assert!(!impulse_of_the_moment(), "the result of previous study");
    assert_eq!(next_word(FORDYCE, "is"), Some("modest"));

    // He chooses Fordyce, and is interrupted three pages in.
    let words_in_sermon = FORDYCE.split_whitespace().count();
    let read = read_aloud(FORDYCE, Some(9));
    assert!(read < words_in_sermon, "Lydia gaped");
    assert_eq!(read, 9);

    // He bears his young cousin no ill-will, and they are absolutely right to raise it.
    assert_eq!(collins.respond("Lydia was very rude."), "You're absolutely right!");

    // Backgammon. Mr. Bennet wins every game and is thanked for each. Whether
    // against a very indifferent antagonist or a very obliging one, the
    // predicate does not say.
    let games = 5;
    let mr_bennet_won = (0..games).filter(|_| mr_bennet.fortune > collins.fortune).count();
    assert_eq!(mr_bennet_won, games);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mr_collins_never_reads_novels() {
        assert_eq!(next_word(FORDYCE, "novels"), Some("is"));
        assert_eq!(next_word(FORDYCE, "is"), Some("modest"), "not 'lost', on balance");
    }

    #[test]
    fn he_knows_how_every_sentence_will_end() {
        assert_eq!(next_word(FORDYCE, "young"), Some("lady"));
        assert_eq!(next_word(FORDYCE, "reads"), Some("sermons"));
        assert_eq!(next_word(FORDYCE, "backgammon"), None);
    }

    #[test]
    fn lydia_interrupts_before_the_end() {
        assert!(read_aloud(FORDYCE, Some(0)) == 0);
        assert_eq!(read_aloud(FORDYCE, None), FORDYCE.split_whitespace().count());
    }

    #[test]
    fn the_instructions_cover_every_occasion() {
        assert!(PATRONESS.contains("closet up stairs"));
    }
}
