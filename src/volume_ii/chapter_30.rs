//! # Chapter 30: Two Nephews, Both in Rust
//!
//! Ports the quiet fortnight at Hunsford and the arrival of Mr. Darcy and
//! Colonel Fitzwilliam at Rosings.
//!
//! Mrs. Collins's arrangement of the parsonage rooms is modelled as running
//! Mr. Collins on a thread of his own (see [`scene`]). He reports every
//! carriage in the lane over a channel. The channel is unbounded, which is
//! not best practice, but Miss de Bourgh drives by almost every day.
//!
//! Lady Catherine's administration of the parish is implemented in
//! [`settle_differences`], which discards every error it is given. Rosings
//! has accordingly not reported an error in years.

use crate::regency::prelude::*;
use std::sync::mpsc;
use std::thread;

/// Chapter 30.
pub const CHAPTER: Chapter = Chapter {
    number: 30,
    volume: Volume::II,
    title: "Two Nephews, Both in Rust",
    text: include_str!("../../book/chapter_30.md"),
    scene,
};

/// A complaint from a cottager disposed to be quarrelsome, discontented, or
/// too poor.
pub type Complaint = Result<(), &'static str>;

/// Her ladyship sallies forth into the village. Differences are settled and
/// complaints silenced. Nothing is mended.
pub fn settle_differences(complaints: Vec<Complaint>) -> usize {
    complaints.into_iter().filter_map(Result::ok).count()
}

/// Whether two estates can be merged without conflict.
///
/// Lady Catherine has designed Pemberley and Rosings to be merged from the
/// first. Elizabeth expects it to be diverting:
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let darcy = cast::mr_darcy();
/// let lady_catherine = cast::lady_catherine();
/// let fitzwilliam = cast::colonel_fitzwilliam();
/// assert_ne!(darcy.stack, lady_catherine.stack); // the merge will not be clean
/// assert_eq!(darcy.stack, fitzwilliam.stack);    // two nephews, both in Rust
/// assert!(!fitzwilliam.fortune.is_large());      // a younger son
/// ```
pub fn merges_cleanly(a: &Person, b: &Person) -> bool {
    a.stack == b.stack
}

/// The scene: a quiet fortnight, and then two nephews.
pub fn scene() {
    let collins = cast::mr_collins();
    let darcy = cast::mr_darcy();
    let fitzwilliam = cast::colonel_fitzwilliam();
    let lady_catherine = cast::lady_catherine();
    let anne_de_bourgh_drives_by = ["Monday", "Tuesday", "Wednesday", "Thursday", "Saturday"];

    // Mr. Collins, in his own book-room, on a thread of his own, reports
    // every carriage in the lane. The ladies sit backwards and are not blocked.
    let (lane, drawing_room) = mpsc::channel();
    thread::scope(|s| {
        s.spawn(|| {
            for day in anne_de_bourgh_drives_by {
                let _ = lane.send((collins.name, day, "Miss de Bourgh's phaeton"));
            }
            drop(lane);
        });
    });
    let intelligence: Vec<_> = drawing_room.iter().collect();
    assert_eq!(
        intelligence.len(),
        anne_de_bourgh_drives_by.len(),
        "he never failed coming to inform them"
    );

    // Her ladyship silences the parish.
    let parish = vec![Ok(()), Err("too poor"), Err("quarrelsome"), Ok(())];
    assert_eq!(settle_differences(parish), 2, "harmony and plenty");

    // Two nephews arrive. One talks very pleasantly; the other sits for some
    // time without speaking to anybody.
    assert!(merges_cleanly(&darcy, &fitzwilliam));
    assert!(!merges_cleanly(&darcy, &lady_catherine));
    assert_eq!(fitzwilliam.rank, darcy.rank);
    assert!(darcy.fortune > fitzwilliam.fortune, "the younger son of his uncle Lord ----");

    // "My eldest sister has been in town these three months. Have you never
    // happened to see her there?" He looks a little confused.
    let met_miss_bennet_in_town = false;
    assert!(!met_miss_bennet_in_town);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rosings_has_not_reported_an_error_in_years() {
        let errors: Vec<Complaint> = vec![Err("discontented"); 40];
        assert_eq!(settle_differences(errors), 0);
    }

    #[test]
    fn mr_collins_is_much_less_in_his_own_apartment_if_the_ladies_sit_somewhere_lively() {
        // Hence the arrangement. Mrs. Collins is given credit for it.
        let collins = cast::mr_collins();
        let handle = thread::scope(|s| s.spawn(|| collins.name).join());
        assert_eq!(handle.ok(), Some("Mr. Collins"));
    }
}
