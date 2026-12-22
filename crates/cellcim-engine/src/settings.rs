//! The versioned settings file that describes a run.
//!
//! Settings are written in TOML:
//!
//! ```toml
//! format_version = 1
//! seed = 42
//! duration_seconds = 86400
//! tick_seconds = 60
//! checkpoint_every_ticks = 60
//! ```
//!
//! Every field is required and unknown fields are errors, so a misspelled or missing setting can
//! never be replaced by a silent default.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The settings format this version reads and writes.
pub const FORMAT_VERSION: u32 = 1;

/// Largest seed allowed. TOML guarantees only signed 64-bit integers.
pub const MAX_SEED: u64 = i64::MAX as u64;

/// Validated settings for one run. Values of this type always satisfy every rule in
/// [`InvalidSettings`], including when they are read back from a checkpoint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawSettings", into = "RawSettings")]
pub struct RunSettings {
    seed: u64,
    duration_seconds: u64,
    tick_seconds: u64,
    checkpoint_every_ticks: u64,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSettings {
    format_version: u32,
    seed: u64,
    duration_seconds: u64,
    tick_seconds: u64,
    checkpoint_every_ticks: u64,
}

/// A setting with a value that is not allowed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InvalidSettings {
    #[error("settings format_version {0} is not supported; this version reads {FORMAT_VERSION}")]
    UnsupportedVersion(i64),
    #[error("seed must be at most {MAX_SEED}")]
    SeedTooLarge,
    #[error("{0} must be at least 1")]
    Zero(&'static str),
    #[error(
        "duration_seconds ({duration}) must be a whole number of ticks of tick_seconds ({tick})"
    )]
    PartialTick { duration: u64, tick: u64 },
}

/// Why a settings file could not be used.
#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("cannot read settings file {}: {source}", path.display())]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("invalid settings: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("invalid settings: {0}")]
    Invalid(#[from] InvalidSettings),
}

impl RunSettings {
    /// Creates settings, checking every value.
    pub fn new(
        seed: u64,
        duration_seconds: u64,
        tick_seconds: u64,
        checkpoint_every_ticks: u64,
    ) -> Result<Self, InvalidSettings> {
        if seed > MAX_SEED {
            return Err(InvalidSettings::SeedTooLarge);
        }
        for (name, value) in [
            ("duration_seconds", duration_seconds),
            ("tick_seconds", tick_seconds),
            ("checkpoint_every_ticks", checkpoint_every_ticks),
        ] {
            if value == 0 {
                return Err(InvalidSettings::Zero(name));
            }
        }
        if !duration_seconds.is_multiple_of(tick_seconds) {
            return Err(InvalidSettings::PartialTick {
                duration: duration_seconds,
                tick: tick_seconds,
            });
        }
        Ok(Self {
            seed,
            duration_seconds,
            tick_seconds,
            checkpoint_every_ticks,
        })
    }

    /// Reads settings from TOML text.
    pub fn from_toml(text: &str) -> Result<Self, SettingsError> {
        // Check the version first, so a file from a newer version gets a message about its
        // version rather than about a field this version does not know.
        #[derive(Deserialize)]
        struct VersionOnly {
            format_version: i64,
        }
        let VersionOnly { format_version } = toml::from_str(text)?;
        if format_version != i64::from(FORMAT_VERSION) {
            return Err(InvalidSettings::UnsupportedVersion(format_version).into());
        }
        Ok(toml::from_str(text)?)
    }

    /// Reads settings from a TOML file.
    pub fn load(path: &Path) -> Result<Self, SettingsError> {
        let text = std::fs::read_to_string(path).map_err(|source| SettingsError::Read {
            path: path.to_owned(),
            source,
        })?;
        Self::from_toml(&text)
    }

    /// The master seed that all random numbers in the run derive from.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Simulated length of the run.
    pub fn duration_seconds(&self) -> u64 {
        self.duration_seconds
    }

    /// Simulated time that one tick covers.
    pub fn tick_seconds(&self) -> u64 {
        self.tick_seconds
    }

    /// How many ticks pass between checkpoints. This does not affect results.
    pub fn checkpoint_every_ticks(&self) -> u64 {
        self.checkpoint_every_ticks
    }

    /// Number of ticks in the whole run.
    pub fn total_ticks(&self) -> u64 {
        self.duration_seconds / self.tick_seconds
    }
}

impl TryFrom<RawSettings> for RunSettings {
    type Error = InvalidSettings;

    fn try_from(raw: RawSettings) -> Result<Self, InvalidSettings> {
        if raw.format_version != FORMAT_VERSION {
            return Err(InvalidSettings::UnsupportedVersion(
                raw.format_version.into(),
            ));
        }
        Self::new(
            raw.seed,
            raw.duration_seconds,
            raw.tick_seconds,
            raw.checkpoint_every_ticks,
        )
    }
}

impl From<RunSettings> for RawSettings {
    fn from(settings: RunSettings) -> Self {
        Self {
            format_version: FORMAT_VERSION,
            seed: settings.seed,
            duration_seconds: settings.duration_seconds,
            tick_seconds: settings.tick_seconds,
            checkpoint_every_ticks: settings.checkpoint_every_ticks,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID: &str = "\
format_version = 1
seed = 42
duration_seconds = 600
tick_seconds = 60
checkpoint_every_ticks = 5
";

    fn error(text: &str) -> String {
        RunSettings::from_toml(text).unwrap_err().to_string()
    }

    #[test]
    fn reads_valid_settings_and_round_trips() {
        let settings = RunSettings::from_toml(VALID).unwrap();
        assert_eq!(settings, RunSettings::new(42, 600, 60, 5).unwrap());
        assert_eq!(settings.total_ticks(), 10);
        let written = toml::to_string(&settings).unwrap();
        assert_eq!(RunSettings::from_toml(&written).unwrap(), settings);
    }

    #[test]
    fn every_field_is_required() {
        for line in VALID.lines() {
            let field = line.split(' ').next().unwrap();
            let message = error(&VALID.replace(line, ""));
            assert!(message.contains(field), "{field}: {message}");
        }
    }

    #[test]
    fn rejects_unknown_fields() {
        let message = error(&format!("{VALID}sede = 1\n"));
        assert!(message.contains("sede"), "{message}");
    }

    #[test]
    fn newer_version_is_reported_before_its_unknown_fields() {
        let text = VALID.replace("format_version = 1", "format_version = 2\nnew_field = true");
        assert!(error(&text).contains("format_version 2 is not supported"));
    }

    #[test]
    fn rejects_values_that_are_not_allowed() {
        assert_eq!(
            RunSettings::new(MAX_SEED + 1, 600, 60, 5),
            Err(InvalidSettings::SeedTooLarge)
        );
        assert!(RunSettings::new(MAX_SEED, 600, 60, 5).is_ok());
        for (from, to, expected) in [
            ("= 600", "= 0", "duration_seconds must be at least 1"),
            ("= 60\n", "= 0\n", "tick_seconds must be at least 1"),
            ("= 5", "= 0", "checkpoint_every_ticks must be at least 1"),
            ("= 600", "= 601", "whole number of ticks"),
            ("= 42", "= -1", "seed"),
            ("= 42", "= 1.5", "seed"),
        ] {
            let message = error(&VALID.replace(from, to));
            assert!(message.contains(expected), "{expected}: {message}");
        }
    }

    #[test]
    fn missing_file_names_the_path() {
        let message = RunSettings::load(Path::new("no-such-settings.toml"))
            .unwrap_err()
            .to_string();
        assert!(message.contains("no-such-settings.toml"), "{message}");
    }
}
