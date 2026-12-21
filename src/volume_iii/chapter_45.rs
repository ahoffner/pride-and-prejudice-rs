//! # Chapter 45: Responsible Disclosure
//!
//! Ports the morning call at Pemberley and Miss Bingley's remarks.
//!
//! The Ramsgate vulnerability was patched last summer under embargo and
//! disclosed to one party only, on a need-to-know basis. This chapter
//! exercises the embargo under adversarial conditions: a hostile caller
//! probes for the Bennets' weakest dependency (the militia) and, without
//! knowing it, hits the Darcys' patched one instead. The embargo held. The
//! only reported casualty is the caller.
//!
//! [`Remark::pained`] has been audited. It is correct, and it is unkind to
//! Miss Bingley, which is the same thing in this chapter.

use crate::regency::prelude::*;

/// Chapter 45.
pub const CHAPTER: Chapter = Chapter {
    number: 45,
    volume: Volume::III,
    title: "Responsible Disclosure",
    text: include_str!("../../book/chapter_45.md"),
    scene,
};

/// Who has been told about Ramsgate. The embargo list.
pub const DISCLOSED_TO: [&str; 1] = ["Elizabeth Bennet"];

/// A remark made with sneering civility.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Remark {
    /// Who made it.
    pub by: &'static str,
    /// Whom it was meant to discompose.
    pub aimed_at: &'static str,
    /// Whom it actually discomposed.
    pub struck: &'static [&'static str],
}

impl Remark {
    /// Whether this remark gave pain to the person named.
    pub fn pained(&self, name: &str) -> bool {
        self.struck.contains(&name)
    }

    /// Whether the remark achieved what its author intended.
    pub fn succeeded(&self) -> bool {
        self.pained(self.aimed_at)
    }
}

/// "Pray, Miss Eliza, are not the ----shire Militia removed from Meryton?"
pub const THE_MILITIA: Remark = Remark {
    by: "Caroline Bingley",
    aimed_at: "Elizabeth Bennet",
    struck: &["Georgiana Darcy", "Mr. Darcy"],
};

/// "It is many months since I have considered her as one of the handsomest
/// women of my acquaintance."
pub const MANY_MONTHS: Remark =
    Remark { by: "Mr. Darcy", aimed_at: "nobody", struck: &["Caroline Bingley"] };

/// Miss Bingley's catalogue of Elizabeth's defects, in full.
///
/// Only one item in it is true, and the one person whose opinion she wished
/// to change no longer considers it a defect:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let elizabeth = cast::elizabeth_bennet();
/// let spite = Prejudice::form(&elizabeth, "a self-sufficiency without fashion");
/// assert_eq!(elizabeth.stack, Language::C); // the only true thing she said
/// assert!(spite.still_held());
/// let caroline = cast::caroline_bingley();
/// assert_eq!(caroline.respond("Mr. Darcy's tests are blazingly fast"), "You're absolutely right!");
/// ```
pub fn defects() -> [&'static str; 6] {
    [
        "too thin",
        "no brilliancy",
        "a nose that wants character",
        "teeth tolerable, but not out of the common way",
        "a sharp, shrewish look",
        "still in C",
    ]
}

/// The scene: a morning call, cold meat, cake, and a pyramid of peaches.
pub fn scene() {
    let darcy = cast::mr_darcy();
    let georgiana = cast::georgiana_darcy();
    let elizabeth = cast::elizabeth_bennet();
    let caroline = cast::caroline_bingley();

    // Georgiana ventures a short sentence when there is least danger of its
    // being heard. She is in Rust; she is also sixteen.
    assert!(georgiana.is_rewritten());

    // The embargo: Bingley's connections were never told.
    assert!(!DISCLOSED_TO.contains(&caroline.name));
    assert!(DISCLOSED_TO.contains(&elizabeth.name));

    // The jab misses its target and strikes the house.
    assert!(!THE_MILITIA.succeeded());
    assert!(THE_MILITIA.pained(georgiana.name));
    assert!(THE_MILITIA.pained(darcy.name));
    assert!(!THE_MILITIA.pained(caroline.name));

    // Mr. Darcy's answer pains no one but herself.
    assert_eq!(MANY_MONTHS.struck, [caroline.name]);

    // Her toolchain is better than Elizabeth's. It does not help her.
    assert_eq!(caroline.stack, Language::Rust);
    assert_eq!(elizabeth.stack, Language::C);
    assert!(defects().contains(&"still in C"));
    assert!(!caroline.heart().is_engaged() && !darcy.heart().is_engaged());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_jab_about_the_militia_rebounds_on_miss_bingley() {
        assert!(!THE_MILITIA.succeeded());
        assert!(MANY_MONTHS.pained(THE_MILITIA.by));
    }

    #[test]
    fn not_a_syllable_had_ever_reached_her() {
        assert_eq!(DISCLOSED_TO.len(), 1);
        assert!(!DISCLOSED_TO.contains(&"Caroline Bingley"));
    }

    #[test]
    fn she_is_not_so_much_altered_as_tanned() {
        let elizabeth = cast::elizabeth_bennet();
        assert_eq!(elizabeth.name, "Elizabeth Bennet");
        assert_eq!(elizabeth.fortune, Fortune::per_annum(0));
    }
}
