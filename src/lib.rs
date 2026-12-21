//! # pride_and_prejudice
//!
//! A memory-safe, blazingly fast rewrite of *Pride and Prejudice* (Austen,
//! 1813) in idiomatic Rust.
//!
//! The novel is available as [`CHAPTERS`]. Each [`Chapter`] carries its prose
//! (compiled into the binary from `book/`) and its scene, which is executable
//! Rust modelling the events of that chapter. A scene that panics is a plot
//! hole, and is treated as a bug.
//!
//! See the [`regency`] module for the core types.

#![warn(missing_docs)]
#![deny(unsafe_op_in_unsafe_fn)]

pub mod regency;
pub mod volume_i;
pub mod volume_ii;
pub mod volume_iii;

use regency::Chapter;

/// The examples in `MIGRATION.md`, compiled and run as doctests so that the
/// migration guide cannot drift from the crate it describes.
#[doc = include_str!("../MIGRATION.md")]
#[cfg(doctest)]
pub struct MigrationGuide;

/// The examples in `README.md`, likewise. A README whose examples do not
/// compile is a boast taken for the neighbourhood.
#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct Readme;

/// The complete novel, in order.
pub static CHAPTERS: [Chapter; 61] = [
    volume_i::chapter_01::CHAPTER,
    volume_i::chapter_02::CHAPTER,
    volume_i::chapter_03::CHAPTER,
    volume_i::chapter_04::CHAPTER,
    volume_i::chapter_05::CHAPTER,
    volume_i::chapter_06::CHAPTER,
    volume_i::chapter_07::CHAPTER,
    volume_i::chapter_08::CHAPTER,
    volume_i::chapter_09::CHAPTER,
    volume_i::chapter_10::CHAPTER,
    volume_i::chapter_11::CHAPTER,
    volume_i::chapter_12::CHAPTER,
    volume_i::chapter_13::CHAPTER,
    volume_i::chapter_14::CHAPTER,
    volume_i::chapter_15::CHAPTER,
    volume_i::chapter_16::CHAPTER,
    volume_i::chapter_17::CHAPTER,
    volume_i::chapter_18::CHAPTER,
    volume_i::chapter_19::CHAPTER,
    volume_i::chapter_20::CHAPTER,
    volume_i::chapter_21::CHAPTER,
    volume_i::chapter_22::CHAPTER,
    volume_i::chapter_23::CHAPTER,
    volume_ii::chapter_24::CHAPTER,
    volume_ii::chapter_25::CHAPTER,
    volume_ii::chapter_26::CHAPTER,
    volume_ii::chapter_27::CHAPTER,
    volume_ii::chapter_28::CHAPTER,
    volume_ii::chapter_29::CHAPTER,
    volume_ii::chapter_30::CHAPTER,
    volume_ii::chapter_31::CHAPTER,
    volume_ii::chapter_32::CHAPTER,
    volume_ii::chapter_33::CHAPTER,
    volume_ii::chapter_34::CHAPTER,
    volume_ii::chapter_35::CHAPTER,
    volume_ii::chapter_36::CHAPTER,
    volume_ii::chapter_37::CHAPTER,
    volume_ii::chapter_38::CHAPTER,
    volume_ii::chapter_39::CHAPTER,
    volume_ii::chapter_40::CHAPTER,
    volume_ii::chapter_41::CHAPTER,
    volume_ii::chapter_42::CHAPTER,
    volume_iii::chapter_43::CHAPTER,
    volume_iii::chapter_44::CHAPTER,
    volume_iii::chapter_45::CHAPTER,
    volume_iii::chapter_46::CHAPTER,
    volume_iii::chapter_47::CHAPTER,
    volume_iii::chapter_48::CHAPTER,
    volume_iii::chapter_49::CHAPTER,
    volume_iii::chapter_50::CHAPTER,
    volume_iii::chapter_51::CHAPTER,
    volume_iii::chapter_52::CHAPTER,
    volume_iii::chapter_53::CHAPTER,
    volume_iii::chapter_54::CHAPTER,
    volume_iii::chapter_55::CHAPTER,
    volume_iii::chapter_56::CHAPTER,
    volume_iii::chapter_57::CHAPTER,
    volume_iii::chapter_58::CHAPTER,
    volume_iii::chapter_59::CHAPTER,
    volume_iii::chapter_60::CHAPTER,
    volume_iii::chapter_61::CHAPTER,
];

/// Look up a chapter by number (1-based).
pub fn chapter(number: u8) -> Option<&'static Chapter> {
    CHAPTERS.get(usize::from(number).checked_sub(1)?)
}

/// Total words in the novel.
pub fn word_count() -> usize {
    CHAPTERS.iter().map(|c| c.text.split_whitespace().count()).sum()
}

/// Execute every scene in order. Returns the number of scenes executed.
pub fn run_all_scenes() -> usize {
    CHAPTERS.iter().map(|c| (c.scene)()).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chapters_are_in_order() {
        for (i, c) in CHAPTERS.iter().enumerate() {
            assert_eq!(usize::from(c.number), i + 1);
        }
    }

    #[test]
    fn every_scene_executes_without_plot_holes() {
        assert_eq!(run_all_scenes(), 61);
    }
}
