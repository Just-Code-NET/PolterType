//! What the Languages pane keeps about packs.

use std::collections::HashMap;

use super::enums::PackIndex;

/// One dictionary on its way.
#[derive(Debug, Clone, Default)]
pub(in crate::settings_ui) struct PackJob {
    /// Bytes received / expected; `total == 0` until the first chunk.
    pub(in crate::settings_ui) done: u64,
    pub(in crate::settings_ui) total: u64,
    /// `true` once a thread is actually downloading, `false` while the
    /// job is waiting for the index.
    pub(in crate::settings_ui) running: bool,
    pub(in crate::settings_ui) error: Option<String>,
}

/// Everything the pane keeps about packs.
#[derive(Debug, Default)]
pub(in crate::settings_ui) struct PackUi {
    pub(in crate::settings_ui) index: PackIndex,
    /// Keyed by dictionary stem.
    pub(in crate::settings_ui) jobs: HashMap<String, PackJob>,
    pub(in crate::settings_ui) filter: String,
}
