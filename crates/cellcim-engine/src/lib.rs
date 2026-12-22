//! Simulation engine for CellCim.
//!
//! This crate contains no simulation behaviour yet. It provides the parts every simulation needs:
//!
//! - [`settings`]: the versioned file that describes a run.
//! - [`rng`]: reproducible random numbers, one independent stream per entity.
//! - [`run`]: the loop that advances a model, saves its progress and resumes it.
//! - [`checkpoint`]: the file format that progress is saved in.

pub mod checkpoint;
pub mod rng;
pub mod run;
pub mod settings;

/// Version of the engine, taken from the crate's package metadata.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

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
