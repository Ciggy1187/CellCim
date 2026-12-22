//! Reproducible random numbers.
//!
//! Each entity has its own [`EntityRng`], so the numbers it draws depend only on the run's master
//! seed and the entity's [`LineageId`], never on thread timing or on other entities.
//!
//! # Algorithm
//!
//! This definition is part of the reproducibility promise. Changing any of it changes the results
//! of every run, and the tests with fixed expected values will fail.
//!
//! - A founder's lineage ID is `SHA-256("cellcim/lineage/founder/v1" || index)`, with the index as
//!   a little-endian `u64`.
//! - A child's lineage ID is `SHA-256("cellcim/lineage/child/v1" || parent ID || birth index)`,
//!   with the birth index as a little-endian `u32`.
//! - An entity's key is `SHA-256("cellcim/entity-rng/v1" || master seed || lineage ID)`, with the
//!   seed as a little-endian `u64`.
//! - Numbers are the ChaCha20 keystream for that key, starting at block 0 with an all-zero nonce,
//!   read as little-endian words. ChaCha20 is specified in RFC 8439; this uses the original
//!   variant with a 64-bit block counter, which produces the same first 2^32 blocks for a zero
//!   nonce.
//!
//! ChaCha20 was chosen for its published specification and because its position can be saved
//! exactly. It is used here for statistical quality, not for security.

use std::fmt;

use rand_chacha::ChaCha20Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Number of 32-bit words in one ChaCha20 stream (2^64 blocks of 16 words).
const STREAM_WORDS: u128 = 1 << 68;

/// Identifies an entity by its ancestry. It has a fixed size however long the lineage is.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct LineageId([u8; 32]);

impl LineageId {
    /// The ID of an entity that exists at the start of a run.
    pub fn founder(index: u64) -> Self {
        Self(hash(&[b"cellcim/lineage/founder/v1", &index.to_le_bytes()]))
    }

    /// The ID of a child. `birth_index` must be different for every child of the same parent.
    pub fn child(&self, birth_index: u32) -> Self {
        Self(hash(&[
            b"cellcim/lineage/child/v1",
            &self.0,
            &birth_index.to_le_bytes(),
        ]))
    }
}

impl fmt::Display for LineageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|byte| write!(f, "{byte:02x}"))
    }
}

impl fmt::Debug for LineageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "LineageId({self})")
    }
}

/// The random number generator of one entity. Saving and loading it keeps its exact position.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "SavedRng", into = "SavedRng")]
pub struct EntityRng(ChaCha20Rng);

#[derive(Serialize, Deserialize)]
struct SavedRng {
    key: [u8; 32],
    word_position: u128,
}

impl EntityRng {
    /// Creates the generator for an entity, at the start of its stream.
    pub fn new(master_seed: u64, lineage: LineageId) -> Self {
        Self(ChaCha20Rng::from_seed(hash(&[
            b"cellcim/entity-rng/v1",
            &master_seed.to_le_bytes(),
            &lineage.0,
        ])))
    }

    /// Returns a uniformly distributed 64-bit integer.
    pub fn next_u64(&mut self) -> u64 {
        self.0.next_u64()
    }

    /// Returns a uniformly distributed number in `[0, 1)`, a multiple of 2^-53.
    pub fn next_f64(&mut self) -> f64 {
        // 53 bits fit an f64 exactly, so no rounding occurs and the result is never 1.
        (self.next_u64() >> 11) as f64 / (1_u64 << 53) as f64
    }
}

impl From<EntityRng> for SavedRng {
    fn from(rng: EntityRng) -> Self {
        Self {
            key: rng.0.get_seed(),
            word_position: rng.0.get_word_pos(),
        }
    }
}

impl TryFrom<SavedRng> for EntityRng {
    type Error = &'static str;

    fn try_from(saved: SavedRng) -> Result<Self, Self::Error> {
        if saved.word_position >= STREAM_WORDS {
            return Err("random number position is out of range");
        }
        let mut rng = ChaCha20Rng::from_seed(saved.key);
        rng.set_word_pos(saved.word_position);
        Ok(Self(rng))
    }
}

/// Hashes the parts one after another. Every caller uses its own tag and fixed-size parts, so two
/// different inputs never produce the same bytes.
fn hash(parts: &[&[u8]]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    for part in parts {
        hasher.update(part);
    }
    hasher.finalize().into()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn keystream_matches_rfc_8439() {
        // RFC 8439, appendix A.1, test vector 1: all-zero key and nonce, block counter 0.
        let mut rng = EntityRng(ChaCha20Rng::from_seed([0; 32]));
        let bytes: Vec<u8> = (0..4).flat_map(|_| rng.next_u64().to_le_bytes()).collect();
        let expected = [
            0x76, 0xb8, 0xe0, 0xad, 0xa0, 0xf1, 0x3d, 0x90, 0x40, 0x5d, 0x6a, 0xe5, 0x53, 0x86,
            0xbd, 0x28, 0xbd, 0xd2, 0x19, 0xb8, 0xa0, 0x8d, 0xed, 0x1a, 0xa8, 0x36, 0xef, 0xcc,
            0x8b, 0x77, 0x0d, 0xc7,
        ];
        assert_eq!(bytes, expected);
    }

    #[test]
    fn derivation_matches_fixed_values() {
        // Calculated independently from the module documentation with Python's hashlib and a
        // separate ChaCha20 implementation.
        let child = LineageId::founder(3).child(1);
        assert_eq!(
            child.to_string(),
            "b841d0f06e12a0033a35463f7d58c2261d98ed081751fc7e1d99d66d1d1a3a9d"
        );
        let mut rng = EntityRng::new(42, child);
        assert_eq!(
            [rng.next_u64(), rng.next_u64()],
            [0x21948ddb22689b3d, 0x953253cba17494d3]
        );
    }

    #[test]
    fn every_seed_and_lineage_has_its_own_stream() {
        let founders = (0..100).map(LineageId::founder);
        let lineages: Vec<LineageId> = founders
            .flat_map(|founder| [founder, founder.child(0), founder.child(1)])
            .collect();
        let first_draws: BTreeSet<u64> = (0..3)
            .flat_map(|seed| lineages.iter().map(move |id| (seed, *id)))
            .map(|(seed, id)| EntityRng::new(seed, id).next_u64())
            .collect();
        assert_eq!(first_draws.len(), 900);
    }

    #[test]
    fn saving_keeps_the_exact_position() {
        let mut rng = EntityRng::new(1, LineageId::founder(0));
        // Covers positions within, at and past the generator's internal buffer.
        for draws in 0..200 {
            let saved = postcard::to_stdvec(&rng).unwrap();
            let mut restored: EntityRng = postcard::from_bytes(&saved).unwrap();
            assert_eq!(rng.clone().next_u64(), restored.next_u64(), "draw {draws}");
            rng.next_u64();
        }
        // An odd word position cannot arise from 64-bit draws, but must also survive.
        rng.0.next_u32();
        let saved = postcard::to_stdvec(&rng).unwrap();
        let mut restored: EntityRng = postcard::from_bytes(&saved).unwrap();
        assert!((0..100).all(|_| rng.next_u64() == restored.next_u64()));
    }

    #[test]
    fn next_f64_is_uniform_in_range() {
        let mut rng = EntityRng::new(7, LineageId::founder(0));
        let mut bins = [0_u32; 10];
        for _ in 0..100_000 {
            let value = rng.next_f64();
            assert!((0.0..1.0).contains(&value));
            bins[(value * 10.0) as usize] += 1;
        }
        // Chi-squared with 9 degrees of freedom exceeds 27.88 with probability 0.001. The seed is
        // fixed, so this cannot fail at random.
        let chi_squared: f64 = bins
            .iter()
            .map(|&count| (f64::from(count) - 10_000.0).powi(2) / 10_000.0)
            .sum();
        assert!(chi_squared < 27.88, "chi-squared was {chi_squared}");
    }
}
