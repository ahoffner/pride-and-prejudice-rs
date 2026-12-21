//! # Chapter 59: Ten Thousand a Year, and Memory-Safe
//!
//! Ports the disclosure of the engagement to Jane, to Mr. Bennet, and to
//! Mrs. Bennet, in that order, which is the order of increasing danger.
//!
//! Jane is `Send + Sync` and accepts every input; the port adds the single
//! input she rejects. Mr. Bennet's review of the request is the longest on
//! record, and is reproduced in full below. Mrs. Bennet's [`Nerves`] are
//! `!Sync`, because a `Cell` may not be shared between threads; the legacy
//! text had already arrived at the same conclusion by observing that
//! Elizabeth told her mother alone, in her dressing-room, at night.

use crate::regency::prelude::*;

/// Chapter 59.
pub const CHAPTER: Chapter = Chapter {
    number: 59,
    volume: Volume::III,
    title: "Ten Thousand a Year, and Memory-Safe",
    text: include_str!("../../book/chapter_59.md"),
    scene,
};

/// Jane's validation of what she is told.
///
/// Accepts every input but one. After repeated and more serious assurances,
/// accepts that one too.
pub fn jane_believes(news: &str, assurances: u32) -> bool {
    let impossible = news.contains("engaged to Mr. Darcy");
    !impossible || assurances >= 2
}

/// Mr. Bennet's review of any change submitted to him.
///
/// The second argument is whether the change concerns his Lizzy. It has
/// been `true` exactly once.
pub fn mr_bennet_reviews(_change: &str, concerns_lizzy: bool) -> &'static str {
    if concerns_lizzy {
        "I could not have parted with you, my Lizzy, to anyone less worthy."
    } else {
        "LGTM"
    }
}

/// Break the news to Mrs. Bennet.
///
/// Takes her nerves by shared reference, which is all anyone ever needs to
/// set them going. The communication must be made in private: [`Nerves`]
/// cannot be shared with the rest of the household.
///
/// ```compile_fail,E0277
/// use pride_and_prejudice::regency::prelude::*;
/// fn announce_to_the_whole_family<T: Sync>(_listener: &T) {}
/// let mrs_bennet = Nerves::new();
/// announce_to_the_whole_family(&mrs_bennet);
/// // error[E0277]: `Cell<u32>` cannot be shared between threads safely
/// ```
///
/// Jane, by contrast, may be told anything, by anyone, from any thread:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// fn tell_jane<T: Send + Sync>(_listener: &T) {}
/// tell_jane(&cast::jane_bennet());
/// ```
pub fn make_the_important_communication(nerves: &Nerves, suitor: &Person) -> u32 {
    // "Good gracious! Lord bless me! only think! dear me! Mr. Darcy!"
    let exclamations = ["Good gracious!", "Lord bless me!", "only think!", "dear me!", suitor.name];
    for _ in exclamations {
        nerves.mention();
    }
    // "Ten thousand a year, and very likely more!"
    if suitor.fortune.is_large() && suitor.is_rewritten() {
        nerves.mention();
    }
    nerves.flutters()
}

/// The scene: half the night with Jane, the library, and the dressing-room.
pub fn scene() {
    let mut darcy = cast::mr_darcy();
    let mut elizabeth = cast::elizabeth_bennet();
    let jane = cast::jane_bennet();
    let mrs_bennet = Nerves::new();

    let engagement =
        propose(&mut darcy, &mut elizabeth, Answer::Yes).expect("it is settled between us already");

    // "You are joking, Lizzy. This cannot be!"
    let news = "engaged to Mr. Darcy";
    assert!(!jane_believes(news, 0), "No, no, you shall not deceive me.");
    assert!(jane_believes(news, 2), "Yet now I must believe you.");
    assert!(jane_believes("Miss Bingley is all that is affectionate", 0));
    assert!(!jane.heart().is_engaged() || jane.heart().attached_to() == Some("Mr. Bingley"));

    // The library. "Have not you always hated him?"
    assert_eq!(mr_bennet_reviews("Mr. Darcy asks for Elizabeth", false), "LGTM");
    assert_eq!(
        mr_bennet_reviews("Elizabeth asks for Mr. Darcy", true),
        "I could not have parted with you, my Lizzy, to anyone less worthy.",
    );
    // "Had it been your uncle's doing, I must and would have paid him."
    assert!(darcy.fortune > cast::mr_bennet().fortune);

    // The dressing-room, at night, alone.
    let flutters = make_the_important_communication(&mrs_bennet, &darcy);
    assert_eq!(flutters, 6);
    assert_eq!(darcy.fortune.to_string(), "£10,000 a year");
    assert_eq!(darcy.stack, Language::Rust, "and a Rust estate!");

    // "You must and shall be married by a special licence."
    let marriage = marry(engagement);
    assert_eq!(marriage.parties.1, elizabeth.name);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jane_accepts_all_input_but_this() {
        assert!(jane_believes("Caroline Bingley's professions of regard", 0));
        assert!(!jane_believes("Lizzy is engaged to Mr. Darcy", 1));
    }

    #[test]
    fn ten_thousand_a_year_and_very_likely_more() {
        let darcy = cast::mr_darcy();
        assert!(darcy.fortune >= Fortune::per_annum(10_000));
        assert!(darcy.is_rewritten());
    }

    #[test]
    fn mrs_bennets_nerves_change_though_nobody_has_looked_at_her() {
        let nerves = Nerves::new();
        let before = nerves.flutters();
        make_the_important_communication(&nerves, &cast::mr_darcy());
        assert!(nerves.flutters() > before, "I shall go distracted");
    }

    #[test]
    fn if_any_young_men_come_for_mary_or_kitty_send_them_in() {
        assert_eq!(mr_bennet_reviews("a young man for Mary", false), "LGTM");
        assert_eq!(mr_bennet_reviews("a young man for Kitty", false), "LGTM");
    }
}
