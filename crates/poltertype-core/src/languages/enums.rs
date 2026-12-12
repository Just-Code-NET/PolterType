//! Enums of the language catalog.

use serde::Deserialize;

/// Where in the world a language is spoken; groups the Settings list and
/// the Windows installer's feature tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Region {
    Europe,
    Americas,
    Africa,
    Asia,
}

/// What can be said about a language's dictionary right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DictionaryState {
    /// Words ship with the app.
    Bundled,
    /// A downloaded pack is installed.
    Installed,
    /// Not on disk, but a pack exists to download.
    Available,
    /// No dictionary exists: detection runs on plausibility alone.
    LayoutOnly,
}
