//! # Chapter 47: Interior Mutability
//!
//! Ports the journey home and the state of Longbourn on arrival.
//!
//! Longbourn is in C and is therefore not modelled here beyond what the
//! prelude provides. We concentrate on three subsystems under load: Mrs.
//! Bennet's nerves, which mutate through any number of shared references
//! (every person who looks in at the door holds one); the entail, which
//! she would like to defeat by holding on; and Mr. Bennet's search of the
//! London road, which is a bisection between the last stage at which
//! Lydia was known to be safe and the first at which she was not.
//!
//! The search is the only part of Longbourn's methods that has ever been
//! proposed for adoption upstream.

use crate::regency::prelude::*;

/// Chapter 47.
pub const CHAPTER: Chapter = Chapter {
    number: 47,
    volume: Volume::III,
    title: "Interior Mutability",
    text: include_str!("../../book/chapter_47.md"),
    scene,
};

/// A stage on the road, and whether the fugitives were seen to pass it in
/// a manner consistent with going to Scotland.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stage {
    /// Where.
    pub place: &'static str,
    /// Whether all was still well there, so far as anyone can tell.
    pub known_good: bool,
}

/// The road from Brighton, as Colonel Forster traced it.
pub const ROAD: [Stage; 5] = [
    Stage { place: "Brighton", known_good: true },
    Stage { place: "Epsom", known_good: true },
    Stage { place: "Clapham", known_good: false }, // the hackney coach
    Stage { place: "Barnet", known_good: false },
    Stage { place: "Hatfield", known_good: false },
];

/// Mr. Bennet's method: halve the road until the first bad stage is found.
///
/// Returns the index of the first stage at which things were not well, and
/// the number of stages he had to inquire at. It requires that every good
/// stage precede every bad one, which is the one respect in which an
/// elopement is orderly.
pub fn bisect(road: &[Stage]) -> (usize, u32) {
    let (mut lo, mut hi, mut inquiries) = (0, road.len(), 0);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        inquiries += 1;
        if road[mid].known_good {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    (lo, inquiries)
}

/// The complaints, in the order Mrs. Bennet lists them to her brother.
pub const SYMPTOMS: [&str; 5] = [
    "tremblings",
    "flutterings, all over me",
    "spasms in my side",
    "pains in my head",
    "beatings at heart",
];

/// Everybody who comes to the door looks in on Mrs. Bennet, holding only a
/// shared reference; her nerves alter nonetheless.
///
/// ```
/// use pride_and_prejudice::regency::prelude::*;
/// let nerves = Nerves::new();
/// let (jane, lizzy, mr_gardiner, mrs_gardiner) = (&nerves, &nerves, &nerves, &nerves);
/// for visitor in [jane, lizzy, mr_gardiner, mrs_gardiner] {
///     visitor.mention(); // however silent, however kindly meant
/// }
/// assert_eq!(nerves.flutters(), 4);
/// ```
///
/// She proposes to keep Longbourn by holding on to it while it is entailed.
/// This does not keep it. It merely prevents the program from compiling,
/// which she would consider a very good outcome:
///
/// ```compile_fail,E0505
/// use pride_and_prejudice::regency::prelude::*;
/// let longbourn = cast::longbourn();
/// let collins = cast::mr_collins();
/// let ours = &longbourn; // "nobody can borrow it back, not for an hour"
/// let _inheritance = entail(longbourn, &collins); // error[E0505]: cannot move out of `longbourn` because it is borrowed
/// assert_eq!(ours.name, "Longbourn");
/// ```
pub fn receive_visitors(nerves: &Nerves, visitors: &[&Person]) -> u32 {
    for _ in visitors {
        nerves.mention();
    }
    nerves.flutters()
}

/// The scene: the road home, the vestibule, the dressing-room, and Lydia's
/// note to Mrs. Forster.
pub fn scene() {
    let jane = cast::jane_bennet();
    let elizabeth = cast::elizabeth_bennet();
    let mr_gardiner = cast::mr_gardiner();
    let mrs_gardiner = cast::mrs_gardiner();
    let mary = cast::mary_bennet();
    let kitty = cast::kitty_bennet();
    let lydia = cast::lydia_bennet();

    // Mr. Bennet's search: Clapham, found in two inquiries rather than five.
    let (first_bad, inquiries) = bisect(&ROAD);
    assert_eq!(ROAD[first_bad].place, "Clapham");
    assert!(inquiries < ROAD.len() as u32);

    // Mrs. Bennet's nerves, under four shared borrows and a dinner.
    let nerves = Nerves::new();
    let flutters = receive_visitors(&nerves, &[&jane, &elizabeth, &mr_gardiner, &mrs_gardiner]);
    assert_eq!(flutters, 4);
    for _ in SYMPTOMS {
        nerves.mention();
    }
    assert!(nerves.flutters() > flutters, "no rest by night nor by day");

    // Mary is mistress enough of herself to moralise; Kitty is not.
    assert_eq!(mary.stack, Language::C);
    assert_eq!(kitty.stack, lydia.stack);

    // "I shall think you a simpleton... sign my name 'Lydia Wickham.'"
    let note = Letter::new(
        "Lydia Bennet",
        "Harriet Forster",
        "You will laugh when you know where I am gone",
    );
    assert!(note.read().contains("laugh"));
    assert_eq!(note.from, "Lydia Bennet", "not yet Wickham");
    assert!(!lydia.heart().is_engaged());

    // The entail, which nobody may borrow back.
    let collins = cast::mr_collins();
    let inheritance = entail(cast::longbourn(), &collins);
    assert_eq!(inheritance.heir, "Mr. Collins");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_were_lost_at_clapham() {
        assert_eq!(ROAD[bisect(&ROAD).0].place, "Clapham");
    }

    #[test]
    fn the_method_answers_on_any_road() {
        let all_good = [Stage { place: "Gretna Green", known_good: true }];
        assert_eq!(bisect(&all_good).0, 1, "had they gone to Scotland, nothing would be found");
    }

    #[test]
    fn nerves_alter_whenever_anybody_looks_in_at_the_door() {
        let nerves = Nerves::new();
        let mary = cast::mary_bennet(); // comes from her books, says nothing useful
        assert_eq!(receive_visitors(&nerves, &[&mary]), 1);
    }
}
