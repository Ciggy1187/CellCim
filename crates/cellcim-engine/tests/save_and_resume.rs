//! Checks that runs are reproducible and can be resumed.
//!
//! The model here is a test placeholder: counters that add random numbers. It represents nothing
//! biological.

use std::fs;
use std::path::Path;

use cellcim_engine::checkpoint::CheckpointError;
use cellcim_engine::rng::{EntityRng, LineageId};
use cellcim_engine::run::{Model, Run};
use cellcim_engine::settings::RunSettings;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Counter {
    lineage: LineageId,
    rng: EntityRng,
    total: u64,
    fraction: f64,
}

impl Counter {
    fn new(seed: u64, lineage: LineageId) -> Self {
        Self {
            lineage,
            rng: EntityRng::new(seed, lineage),
            total: 0,
            fraction: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Counters(Vec<Counter>);

impl Counters {
    fn new(settings: &RunSettings) -> Self {
        let founders = (0..50).map(LineageId::founder);
        Self(
            founders
                .map(|id| Counter::new(settings.seed(), id))
                .collect(),
        )
    }
}

impl Model for Counters {
    const NAME: &'static str = "test-counters";

    fn step(&mut self, settings: &RunSettings, tick: u64) {
        self.0.par_iter_mut().for_each(|counter| {
            // Uneven work, so that threads finish in varying order.
            for _ in 0..=(counter.rng.next_u64() % 50) {
                counter.total = counter.total.wrapping_add(counter.rng.next_u64());
                counter.fraction += counter.rng.next_f64();
            }
        });
        // Adds one entity per tick, so that new lineages are covered too.
        let parent = self.0[tick as usize % self.0.len()].lineage;
        let child = parent.child(u32::try_from(tick).unwrap());
        self.0.push(Counter::new(settings.seed(), child));
    }
}

fn settings(seed: u64) -> RunSettings {
    RunSettings::new(seed, 40 * 60, 60, 7).unwrap()
}

fn uninterrupted(seed: u64) -> Counters {
    let directory = tempfile::tempdir().unwrap();
    let settings = settings(seed);
    let mut run = Run::new(settings.clone(), Counters::new(&settings));
    run.finish(&directory.path().join("run.ckpt")).unwrap();
    assert_eq!(run.completed_ticks(), 40);
    run.model().clone()
}

fn save_new_run(path: &Path) -> Vec<u8> {
    let settings = settings(1);
    Run::new(settings.clone(), Counters::new(&settings))
        .save(path)
        .unwrap();
    fs::read(path).unwrap()
}

#[test]
fn same_seed_gives_same_result_on_any_number_of_threads() {
    let run_with = |threads, seed| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap()
            .install(|| uninterrupted(seed))
    };
    let expected = run_with(1, 42);
    for threads in [2, 3, 8] {
        assert_eq!(run_with(threads, 42), expected, "{threads} threads");
    }
    assert_ne!(run_with(1, 43), expected);
}

#[test]
fn resumed_run_matches_uninterrupted_run() {
    let expected = uninterrupted(42);
    // Stops at every point after the first checkpoint, both on and between checkpoints. The run is
    // dropped without saving, as in a crash, so work since the last checkpoint is repeated.
    for stop_after in 7..=40 {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("run.ckpt");
        let settings = settings(42);
        let mut run = Run::new(settings.clone(), Counters::new(&settings));
        for _ in 0..stop_after {
            run.advance(&path).unwrap();
        }
        drop(run);

        let mut resumed = Run::<Counters>::resume(&path).unwrap();
        let last_saved = if stop_after == 40 {
            40
        } else {
            stop_after / 7 * 7
        };
        assert_eq!(resumed.completed_ticks(), last_saved);
        assert_eq!(resumed.settings(), &settings);
        resumed.finish(&path).unwrap();
        assert_eq!(resumed.model(), &expected, "stopped after {stop_after}");
    }
}

#[test]
fn finished_run_does_not_advance() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("run.ckpt");
    let settings = settings(1);
    let mut run = Run::new(settings.clone(), Counters::new(&settings));
    run.finish(&path).unwrap();
    let before = run.model().clone();
    run.advance(&path).unwrap();
    assert_eq!((run.completed_ticks(), run.model()), (40, &before));
}

#[test]
fn interrupted_save_keeps_the_previous_checkpoint() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("run.ckpt");
    save_new_run(&path);
    // What a crash during the next save leaves behind.
    let leftover = directory.path().join("run.ckpt.tmp");
    fs::write(&leftover, b"partial").unwrap();

    let mut run = Run::<Counters>::resume(&path).unwrap();
    run.finish(&path).unwrap();
    assert!(Run::<Counters>::resume(&path).unwrap().is_finished());
    assert!(!leftover.exists());
}

#[test]
fn damaged_checkpoints_are_rejected() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("run.ckpt");
    let good = save_new_run(&path);
    let load = |bytes: &[u8]| {
        fs::write(&path, bytes).unwrap();
        Run::<Counters>::resume(&path)
    };
    assert!(load(&good).is_ok());

    for position in 0..good.len() {
        let mut bad = good.clone();
        bad[position] ^= 1;
        assert!(load(&bad).is_err(), "changed byte {position}");
    }
    for length in 0..good.len() {
        assert!(load(&good[..length]).is_err(), "cut to {length} bytes");
    }
    let mut longer = good.clone();
    longer.push(0);
    assert!(matches!(load(&longer), Err(CheckpointError::Damaged)));

    let mut newer = good.clone();
    newer[8] = 2;
    assert!(matches!(
        load(&newer),
        Err(CheckpointError::UnsupportedVersion(2))
    ));
    assert!(matches!(
        load(b"something else"),
        Err(CheckpointError::NotACheckpoint)
    ));
}

#[test]
fn checkpoint_of_another_model_is_rejected() {
    #[derive(Debug, Serialize, Deserialize)]
    struct Other;
    impl Model for Other {
        const NAME: &'static str = "test-other";
        fn step(&mut self, _: &RunSettings, _: u64) {}
    }

    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("run.ckpt");
    save_new_run(&path);
    assert!(matches!(
        Run::<Other>::resume(&path),
        Err(CheckpointError::ModelMismatch { .. })
    ));
}
