//! What the pack download reports.

use std::sync::Arc;

use poltertype_update::{PackManifest, PackProgress};

/// The signed pack index, as far as this window has got with it.
#[derive(Debug, Clone, Default)]
pub(in crate::settings_ui) enum PackIndex {
    /// Not asked for: nothing leaves the machine until the user presses
    /// a download button.
    #[default]
    Idle,
    Loading,
    Ready(Arc<PackManifest>),
    Failed,
}

/// What a download thread tells the window.
#[derive(Debug, Clone)]
pub(in crate::settings_ui) enum PackEvent {
    Progress(String, PackProgress),
    Done(String, Result<(), String>),
}
