//! # Chapter 35: A Blameless Account of Two Incidents
//!
//! Ports Mr. Darcy's letter, delivered at the park gate at Rosings.
//!
//! The legacy implementation was a private letter in a very close hand. We
//! have retained it verbatim and given it the structure now expected of any
//! account of an incident: summary, timeline, root cause, contributing
//! factors and remediation. The format is blameless by policy. We have
//! verified that [`Incident::assigns_blame`] returns `false` for both
//! incidents, and we have also verified the root causes. Reviewers who see
//! a tension between these two facts are asked to raise it with the author,
//! who is in Kent, and is not expected to change his mind.
//!
//! There is no `unsafe` in this module. Mr. Wickham asked for some. See
//! [`scene`].

use crate::regency::prelude::*;

/// Chapter 35.
pub const CHAPTER: Chapter = Chapter {
    number: 35,
    volume: Volume::II,
    title: "A Blameless Account of Two Incidents",
    text: include_str!("../../book/chapter_35.md"),
    scene,
};

/// One incident, as written up at eight o'clock in the morning at Rosings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Incident {
    /// What it is called in the heading.
    pub title: &'static str,
    /// What happened, in order.
    pub timeline: &'static [&'static str],
    /// Why it happened.
    pub root_cause: &'static str,
    /// What is to be done. `None` means "I have not yet learnt to condemn them."
    pub remediation: Option<&'static str>,
}

impl Incident {
    /// Whether this account assigns blame to any person.
    ///
    /// It does not. The format forbids it. Please see `root_cause`.
    pub const fn assigns_blame(&self) -> bool {
        false
    }
}

/// The first incident: Mr. Bingley detached from Miss Bennet.
pub const NETHERFIELD: Incident = Incident {
    title: "The First Incident: Netherfield",
    timeline: &[
        "26 Nov., evening: the ball; Sir William reports a general expectation",
        "27 Nov.: Bingley leaves for London, with the design of soon returning",
        "28 Nov.: his sisters and I follow him",
        "the same week: the remonstrance; the assurance of indifference",
        "January: Miss Bennet in town; the fact concealed",
    ],
    root_cause: "the lady's indifference, as judged from one evening's telemetry",
    remediation: None,
};

/// The second incident: Mr. Wickham, at Pemberley, in town and at Ramsgate.
pub const WICKHAM: Incident = Incident {
    title: "The Second Incident: Mr. Wickham",
    timeline: &[
        "the elder Mr. Darcy dies; a maintainership is recommended for his godson",
        "Wickham resolves against taking orders, and asks for money instead",
        "Wickham accepts three thousand pounds, and resigns all claim",
        "the incumbent dies; Wickham applies for the maintainership after all",
        "last summer: Ramsgate",
    ],
    root_cause: "Mr. Wickham",
    remediation: Some("Mrs. Younge removed; two guardians must now approve"),
};

/// A branch that may not be merged into without the approval of every
/// required reviewer. Miss Darcy's affairs are kept on one.
#[derive(Debug)]
pub struct ProtectedBranch {
    /// Who must approve.
    pub required: &'static [&'static str],
}

impl ProtectedBranch {
    /// Whether a merge with these approvals may proceed.
    pub fn may_merge(&self, approvals: &[&str]) -> bool {
        self.required.iter().all(|r| approvals.contains(r))
    }
}

/// Georgiana's branch, as it was configured at Ramsgate.
pub const RAMSGATE: ProtectedBranch = ProtectedBranch { required: &["Mrs. Younge"] };

/// Georgiana's branch, as it is configured now.
pub const AFTER_RAMSGATE: ProtectedBranch =
    ProtectedBranch { required: &["Mr. Darcy", "Colonel Fitzwilliam"] };

/// The letter, as delivered. Two sheets, written quite through, and the
/// envelope likewise full.
pub const THE_LETTER: Letter = Letter::new(
    "Mr. Darcy",
    "Elizabeth Bennet",
    "Summary. Timeline. Contributing factors. Root cause: Mr. Wickham. \
     Remediation. Verification: consult Colonel Fitzwilliam. God bless you.",
);

/// The scene: the park gate, and a letter which she instinctively took.
///
/// The letter passes by value from his hand to hers. `Letter` is not
/// `Clone`; there is one letter, and she has it.
///
/// Mr. Wickham's application for the living, after he had taken the money,
/// required the patron to vouch for something he knew to be false. Mr.
/// Darcy declined to write the `unsafe` block, and the compiler declined to
/// proceed without one:
///
/// ```compile_fail,E0133
/// use pride_and_prejudice::regency::prelude::*;
///
/// /// Present a clergyman to the Pemberley living.
/// ///
/// /// # Safety
/// /// The clergyman must intend to take orders, and must not already have
/// /// been paid three thousand pounds in lieu of them.
/// unsafe fn present_to_the_living(_clergyman: &Person) {}
///
/// let wickham = cast::mr_wickham();
/// present_to_the_living(&wickham); // error[E0133]: call to unsafe function is unsafe
/// ```
///
/// "You will hardly blame me for refusing to comply with this entreaty."
pub fn scene() {
    let darcy = cast::mr_darcy();
    let wickham = cast::mr_wickham();
    let georgiana = cast::georgiana_darcy();

    // "Will you do me the honour of reading that letter?" It moves.
    let in_his_hand = THE_LETTER;
    let in_hers = in_his_hand;
    assert_eq!(in_hers.from, darcy.name);
    assert!(in_hers.read().contains("God bless you"));

    // Both incidents are written up without blame.
    for incident in [NETHERFIELD, WICKHAM] {
        assert!(!incident.assigns_blame(), "this is a blameless account");
        assert!(!incident.timeline.is_empty());
    }
    assert_eq!(WICKHAM.root_cause, wickham.name);
    assert!(NETHERFIELD.root_cause.contains("telemetry"));
    assert_eq!(NETHERFIELD.remediation, None, "I have not yet learnt to condemn them");

    // The living: offered, declined, paid for, and asked for again.
    let legacy = 1_000_u32;
    let in_lieu = 3_000_u32;
    assert!(in_lieu > legacy, "some more immediate pecuniary advantage");

    // Ramsgate: one compromised reviewer was enough. It is not now.
    assert!(RAMSGATE.may_merge(&["Mrs. Younge"]), "a near miss");
    assert!(!AFTER_RAMSGATE.may_merge(&["Mrs. Younge"]));
    assert!(!AFTER_RAMSGATE.may_merge(&[wickham.name]));
    assert!(AFTER_RAMSGATE.may_merge(&[darcy.name, "Colonel Fitzwilliam"]));
    assert!(!georgiana.heart().is_engaged(), "Georgiana acknowledged the whole");

    // "Thirty thousand pounds", at five per cent.
    assert_eq!(georgiana.fortune, Fortune::per_annum(30_000 / 20));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_account_assigns_no_blame() {
        assert!(!WICKHAM.assigns_blame());
    }

    #[test]
    fn the_root_cause_is_mr_wickham() {
        assert_eq!(WICKHAM.root_cause, "Mr. Wickham");
    }

    #[test]
    fn he_took_the_money_instead_of_the_maintainership() {
        assert!(WICKHAM.timeline.iter().any(|e| e.contains("three thousand pounds")));
        assert!(
            WICKHAM.timeline.iter().position(|e| e.contains("three thousand"))
                < WICKHAM.timeline.iter().position(|e| e.contains("after all"))
        );
    }

    #[test]
    fn bingley_was_detached_on_insufficient_telemetry() {
        assert!(NETHERFIELD.root_cause.contains("one evening"));
    }

    #[test]
    fn mrs_younge_cannot_approve_alone() {
        assert!(!AFTER_RAMSGATE.may_merge(&["Mrs. Younge"]));
    }

    #[test]
    fn colonel_fitzwilliam_may_be_consulted() {
        assert!(THE_LETTER.read().contains("Colonel Fitzwilliam"));
    }
}
