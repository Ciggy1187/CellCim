//! Simulation engine for CellCim.
//!
//! This crate contains no simulation behaviour yet. It provides the parts every simulation needs:
//!
//! - [`settings`]: the versioned file that describes a run.
//! - [`rng`]: reproducible random numbers, one independent stream per entity.
//! - [`run`]: the loop that advances a model, saves its progress and resumes it.
//! - [`checkpoint`]: the file format that progress is saved in.
//! - [`constants`]: constants with a record of where each one came from.

pub mod checkpoint;
pub mod constants;
pub mod rng;
pub mod run;
pub mod settings;

/// Version of the engine, taken from the crate's package metadata.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Reads only the `format_version` of a TOML file. Checking it before anything else gives a file
/// from a newer version a message about its version, not about a field this version does not know.
fn toml_format_version(text: &str) -> Result<i64, toml::de::Error> {
    #[derive(serde::Deserialize)]
    struct VersionOnly {
        format_version: i64,
    }
    toml::from_str(text).map(|VersionOnly { format_version }| format_version)
}

#[cfg(test)]
mod tests {
    use super::VERSION;

    #[test]
    fn version_is_major_minor_patch() {
        let parts: Vec<&str> = VERSION.split('.').collect();
        assert_eq!(parts.len(), 3, "unexpected version: {VERSION}");
        assert!(parts.iter().all(|part| part.parse::<u64>().is_ok()));
    }
}
