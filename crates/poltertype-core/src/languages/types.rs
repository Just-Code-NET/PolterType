//! Plain data of the language catalog.

use serde::Deserialize;

use super::enums::Region;

/// One row of the catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Language {
    /// Layout file stem (`uk_ua`).
    pub stem: String,
    /// Layout id as the OS backends report it (`uk-UA`).
    pub id: String,
    /// The language in its own words.
    pub name: String,
    /// The language in English.
    pub english: String,
    pub region: Region,
    /// Stem of the wordlist behind it. Differs from `stem` for a regional
    /// keyboard that shares its language's dictionary.
    pub dictionary: String,
    /// The dictionary is not in the installers: it is a language pack.
    pub downloadable: bool,
}

#[derive(Deserialize)]
pub(super) struct CatalogFile {
    pub(super) languages: Vec<RawLanguage>,
}

#[derive(Deserialize)]
pub(super) struct RawLanguage {
    pub(super) stem: String,
    pub(super) id: String,
    pub(super) name: String,
    pub(super) english: String,
    pub(super) region: Region,
    #[serde(default)]
    pub(super) dictionary: Option<String>,
    #[serde(default)]
    pub(super) download: bool,
}
