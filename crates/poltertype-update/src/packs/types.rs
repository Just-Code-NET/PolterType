//! The pack index and the progress of an install.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// One file of a pack. `url` points at the gzip of it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PackFile {
    /// Final name on disk, e.g. `nl_nl.fst`.
    pub name: String,
    pub url: String,
    /// Lowercase hex SHA-256 of the **compressed** bytes at `url`.
    pub sha256: String,
    /// Compressed size in bytes.
    pub size: u64,
}

/// Everything one dictionary needs.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct Pack {
    pub files: Vec<PackFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PackManifest {
    pub schema: u32,
    /// [`super::PACK_FORMAT`] the files were written in.
    pub format: u32,
    /// Keyed by dictionary stem (`nl_nl`).
    pub packs: HashMap<String, Pack>,
    #[serde(default)]
    pub signature: Option<String>,
}

/// Progress of one install, for a progress bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PackProgress {
    pub done: u64,
    pub total: u64,
}
