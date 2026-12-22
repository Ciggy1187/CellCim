//! Advances a model tick by tick, saving progress so that a run can be resumed.

use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::checkpoint::{self, CheckpointError};
use crate::settings::RunSettings;

/// Something that can be simulated.
///
/// The serialized form must hold everything that affects later ticks, including random number
/// generators. Anything left out is lost when a run is resumed.
pub trait Model: Serialize + DeserializeOwned {
    /// Name stored in checkpoints, so that one model is never resumed as another.
    const NAME: &'static str;

    /// Advances the model by one tick. Ticks are numbered from 0.
    ///
    /// The result must depend only on the model's state and the arguments, not on thread count
    /// or timing.
    fn step(&mut self, settings: &RunSettings, tick: u64);
}

/// A run in progress.
#[derive(Debug)]
pub struct Run<M> {
    settings: RunSettings,
    completed_ticks: u64,
    model: M,
}

impl<M: Model> Run<M> {
    /// Starts a new run from the model's initial state.
    pub fn new(settings: RunSettings, model: M) -> Self {
        Self {
            settings,
            completed_ticks: 0,
            model,
        }
    }

    /// Continues a run from a checkpoint. The settings are the ones the run started with.
    pub fn resume(checkpoint: &Path) -> Result<Self, CheckpointError> {
        let (settings, completed_ticks, model) = checkpoint::load(checkpoint, M::NAME)?;
        Ok(Self {
            settings,
            completed_ticks,
            model,
        })
    }

    /// Advances one tick, then saves a checkpoint if one is due or the run has just finished.
    /// Does nothing if the run was already finished.
    ///
    /// If saving fails, the tick still counts as completed. Calling [`Run::save`] tries again.
    pub fn advance(&mut self, checkpoint: &Path) -> Result<(), CheckpointError> {
        if self.is_finished() {
            return Ok(());
        }
        self.model.step(&self.settings, self.completed_ticks);
        self.completed_ticks += 1;
        let due = self
            .completed_ticks
            .is_multiple_of(self.settings.checkpoint_every_ticks());
        if due || self.is_finished() {
            self.save(checkpoint)?;
        }
        Ok(())
    }

    /// Advances until the run is finished, saving checkpoints along the way.
    pub fn finish(&mut self, checkpoint: &Path) -> Result<(), CheckpointError> {
        while !self.is_finished() {
            self.advance(checkpoint)?;
        }
        Ok(())
    }

    /// Saves a checkpoint now, replacing any earlier one at the same path.
    pub fn save(&self, checkpoint: &Path) -> Result<(), CheckpointError> {
        checkpoint::save(
            checkpoint,
            M::NAME,
            &self.settings,
            self.completed_ticks,
            &self.model,
        )
    }

    /// Whether every tick has been completed.
    pub fn is_finished(&self) -> bool {
        self.completed_ticks >= self.settings.total_ticks()
    }

    /// Number of ticks completed so far.
    pub fn completed_ticks(&self) -> u64 {
        self.completed_ticks
    }

    /// The settings of this run.
    pub fn settings(&self) -> &RunSettings {
        &self.settings
    }

    /// The model in its current state.
    pub fn model(&self) -> &M {
        &self.model
    }
}
