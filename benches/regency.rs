//! # Regency benchmarks
//!
//! Micro-benchmarks for the core operations of the novel, measured with
//! Criterion. These are the numbers Mr. Bingley quotes at dinner and Sir
//! William Lucas repeats incorrectly the following week.
//!
//! Run with `cargo bench`. For the end-to-end comparison against the 1813
//! legacy implementation, see `tools/bench.sh`.
//!
//! Measurement times are kept short on purpose: the reference machine has
//! two cores, and Mr. Darcy does not hold with vanity benchmarks that take
//! longer to run than the novel takes to read.

use std::hint::black_box;
use std::time::Duration;

use criterion::{criterion_group, criterion_main, Criterion};
use pride_and_prejudice::regency::prelude::*;
use pride_and_prejudice::{chapter, run_all_scenes, word_count, CHAPTERS};

/// Chapter lookup. In the legacy implementation this involved turning pages.
fn bench_chapter_lookup(c: &mut Criterion) {
    let mut g = c.benchmark_group("chapter_lookup");
    g.bench_function("chapter(1)", |b| b.iter(|| chapter(black_box(1))));
    g.bench_function("chapter(34) hunsford", |b| b.iter(|| chapter(black_box(34))));
    g.bench_function("chapter(62) lydia's request", |b| b.iter(|| chapter(black_box(62))));
    g.finish();
}

/// Word count of the whole novel. Mary's preferred benchmark.
fn bench_word_count(c: &mut Criterion) {
    c.bench_function("word_count (whole novel)", |b| b.iter(word_count));
}

/// Time to resolution of all plot holes: execute every scene in order.
fn bench_run_all_scenes(c: &mut Criterion) {
    c.bench_function("run_all_scenes (time to resolution of all plot holes)", |b| {
        b.iter(|| {
            let n = run_all_scenes();
            assert_eq!(n, CHAPTERS.len());
            n
        })
    });
}

/// Time to first proposal, and onwards to marriage.
fn bench_proposals(c: &mut Criterion) {
    let mut g = c.benchmark_group("proposals");

    // The fast path: Jane is Send + Sync and says yes.
    g.bench_function("bingley -> jane (time to first proposal)", |b| {
        b.iter(|| {
            let mut bingley = cast::mr_bingley();
            let mut jane = cast::jane_bennet();
            let engagement = propose(&mut bingley, &mut jane, black_box(Answer::Yes))
                .expect("Jane does not refuse");
            marry(engagement)
        })
    });

    // The slow path: one refusal at Hunsford, a letter, a visit to
    // Derbyshire, and a second proposal that compiles.
    g.bench_function("darcy -> elizabeth (full arc, ch. 34 to 58)", |b| {
        b.iter(|| {
            let mut darcy = cast::mr_darcy();
            let mut elizabeth = cast::elizabeth_bennet();
            let refused = propose(
                &mut darcy,
                &mut elizabeth,
                black_box(Answer::No("the last man in the world")),
            );
            assert!(refused.is_err());
            let letter = Letter::new("Mr. Darcy", "Elizabeth Bennet", "Be not alarmed, Madam");
            for _ in 0..black_box(7) {
                black_box(letter.read());
            }
            let prejudice = Prejudice::form(&darcy, "first impressions");
            prejudice.overcome();
            let engagement = propose(&mut darcy, &mut elizabeth, Answer::Yes)
                .expect("the second proposal compiles");
            marry(engagement)
        })
    });

    // Mr. Collins: two proposals in three days. Measured for completeness.
    g.bench_function("collins -> elizabeth -> charlotte", |b| {
        b.iter(|| {
            let mut collins = cast::mr_collins();
            let mut elizabeth = cast::elizabeth_bennet();
            let mut charlotte = cast::charlotte_lucas();
            let _ = propose(
                &mut collins,
                &mut elizabeth,
                black_box(Answer::No("You could not make me happy")),
            );
            let engagement = propose(&mut collins, &mut charlotte, Answer::Yes)
                .expect("Charlotte asks only a comfortable home");
            marry(engagement)
        })
    });
    g.finish();
}

/// The entail: Longbourn moves to Mr. Collins. Zero-cost, and that is the
/// problem.
fn bench_entail(c: &mut Criterion) {
    c.bench_function("entail(longbourn -> collins)", |b| {
        b.iter(|| {
            let collins = cast::mr_collins();
            entail(black_box(cast::longbourn()), &collins)
        })
    });
}

/// Mrs. Bennet's nerves: interior mutability under a shared reference.
fn bench_nerves(c: &mut Criterion) {
    let nerves = Nerves::new();
    c.bench_function("nerves.mention()", |b| b.iter(|| black_box(&nerves).mention()));
}

fn config() -> Criterion {
    Criterion::default()
        .sample_size(20)
        .warm_up_time(Duration::from_millis(300))
        .measurement_time(Duration::from_secs(1))
}

criterion_group! {
    name = regency;
    config = config();
    targets = bench_chapter_lookup, bench_word_count, bench_run_all_scenes,
              bench_proposals, bench_entail, bench_nerves
}
criterion_main!(regency);
