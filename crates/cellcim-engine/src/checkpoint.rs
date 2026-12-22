//! The file format that a run's progress is saved in.
//!
//! # Format, version 1
//!
//! All integers are little-endian.
//!
//! | Bytes | Content |
//! | --- | --- |
//! | 8 | The text `CELLCIM` followed by a zero byte |
//! | 4 | Format version, `u32` |
//! | 8 | Body length, `u64` |
//! | body length | Header, then the model's state, both in [postcard] encoding |
//! | 32 | SHA-256 of everything before it |
//!
//! The checksum detects damage. It does not prove who wrote the file.
//!
//! [postcard]: https://postcard.jamesmunns.com/wire-format

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::settings::RunSettings;

/// The checkpoint format this version reads and writes.
pub const FORMAT_VERSION: u32 = 1;

const MAGIC: &[u8; 8] = b"CELLCIM\0";
const PREFIX_LEN: usize = 8 + 4 + 8;
const CHECKSUM_LEN: usize = 32;

/// Why a checkpoint could not be saved or loaded.
#[derive(Debug, thiserror::Error)]
pub enum CheckpointError {
    #[error("cannot access checkpoint {}: {source}", path.display())]
    Io { path: PathBuf, source: io::Error },
    #[error("the file is not a CellCim checkpoint")]
    NotACheckpoint,
    #[error("checkpoint format {0} is not supported; this version reads {FORMAT_VERSION}")]
    UnsupportedVersion(u32),
    #[error("the checkpoint is damaged or incomplete")]
    Damaged,
    #[error(
        "the checkpoint was made by engine {found}, but this is {}; resuming could change results",
        crate::VERSION
    )]
    EngineMismatch { found: String },
    #[error("the checkpoint holds a {found:?} model, not {expected:?}")]
    ModelMismatch {
        found: String,
        expected: &'static str,
    },
    #[error("cannot encode or decode the checkpoint: {0}")]
    Encoding(#[from] postcard::Error),
}

#[derive(Serialize, Deserialize)]
struct Header {
    engine_version: String,
    model_name: String,
    settings: RunSettings,
    completed_ticks: u64,
}

/// Saves a checkpoint, replacing any earlier one at `path`.
///
/// The data is written to a temporary file next to `path` and then renamed over it, so an
/// interruption leaves either the old checkpoint or the new one, never a partial file.
pub(crate) fn save<S: Serialize>(
    path: &Path,
    model_name: &str,
    settings: &RunSettings,
    completed_ticks: u64,
    state: &S,
) -> Result<(), CheckpointError> {
    let header = Header {
        engine_version: crate::VERSION.to_owned(),
        model_name: model_name.to_owned(),
        settings: settings.clone(),
        completed_ticks,
    };
    let body = postcard::to_extend(&header, Vec::new())?;
    let body = postcard::to_extend(state, body)?;

    let mut prefix = Vec::with_capacity(PREFIX_LEN);
    prefix.extend_from_slice(MAGIC);
    prefix.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    prefix.extend_from_slice(&(body.len() as u64).to_le_bytes());
    let checksum = Sha256::new()
        .chain_update(&prefix)
        .chain_update(&body)
        .finalize();

    replace_file(path, &[&prefix, &body, &checksum]).map_err(|source| CheckpointError::Io {
        path: path.to_owned(),
        source,
    })
}

/// Loads a checkpoint, returning its settings, the number of completed ticks and the state.
pub(crate) fn load<S: DeserializeOwned>(
    path: &Path,
    model_name: &'static str,
) -> Result<(RunSettings, u64, S), CheckpointError> {
    let bytes = fs::read(path).map_err(|source| CheckpointError::Io {
        path: path.to_owned(),
        source,
    })?;
    let (header, state) = postcard::take_from_bytes::<Header>(checked_body(&bytes)?)?;
    // Checked before the state is decoded, because its layout depends on both.
    if header.engine_version != crate::VERSION {
        return Err(CheckpointError::EngineMismatch {
            found: header.engine_version,
        });
    }
    if header.model_name != model_name {
        return Err(CheckpointError::ModelMismatch {
            found: header.model_name,
            expected: model_name,
        });
    }
    let (state, rest) = postcard::take_from_bytes(state)?;
    if !rest.is_empty() || header.completed_ticks > header.settings.total_ticks() {
        return Err(CheckpointError::Damaged);
    }
    Ok((header.settings, header.completed_ticks, state))
}

/// Checks everything around the body and returns the body.
fn checked_body(bytes: &[u8]) -> Result<&[u8], CheckpointError> {
    let rest = bytes
        .strip_prefix(MAGIC)
        .ok_or(CheckpointError::NotACheckpoint)?;
    let (version, rest) = rest.split_first_chunk().ok_or(CheckpointError::Damaged)?;
    let version = u32::from_le_bytes(*version);
    if version != FORMAT_VERSION {
        return Err(CheckpointError::UnsupportedVersion(version));
    }
    let (body_len, rest) = rest.split_first_chunk().ok_or(CheckpointError::Damaged)?;
    let (body, checksum) = rest
        .split_last_chunk::<CHECKSUM_LEN>()
        .ok_or(CheckpointError::Damaged)?;
    let signed = &bytes[..bytes.len() - CHECKSUM_LEN];
    if u64::from_le_bytes(*body_len) != body.len() as u64
        || Sha256::digest(signed).as_slice() != checksum
    {
        return Err(CheckpointError::Damaged);
    }
    Ok(body)
}

fn replace_file(path: &Path, parts: &[&[u8]]) -> io::Result<()> {
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    let temporary = PathBuf::from(temporary);

    let mut file = File::create(&temporary)?;
    for part in parts {
        file.write_all(part)?;
    }
    // The data must be on disk before the rename, or a power cut could leave an empty file.
    file.sync_all()?;
    drop(file);
    fs::rename(&temporary, path)?;

    // On Unix the rename itself is only durable once the directory is synced. Windows has no
    // equivalent for directories.
    #[cfg(unix)]
    {
        let directory = match path.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent,
            _ => Path::new("."),
        };
        File::open(directory)?.sync_all()?;
    }
    Ok(())
}
