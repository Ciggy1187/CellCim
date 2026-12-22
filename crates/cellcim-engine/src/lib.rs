//! Simulation engine for CellCim.
//!
//! This crate contains no simulation behaviour yet. It only exposes its version.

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
