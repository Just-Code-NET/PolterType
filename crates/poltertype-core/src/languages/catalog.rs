//! Reading the catalog, and asking what of it is on disk.

use std::path::{Path, PathBuf};

use super::consts::CATALOG_FILE;
use super::enums::DictionaryState;
use super::types::{CatalogFile, Language};

/// Parse a catalog. A malformed file yields an empty list rather than an
/// error: the language list is a convenience, never a reason not to start.
pub fn parse_catalog(text: &str) -> Vec<Language> {
    let Ok(file) = toml::from_str::<CatalogFile>(text) else {
        return Vec::new();
    };
    // A regional keyboard borrows its language's dictionary, and with it
    // the language's way of being obtained: `nl-BE` is downloadable
    // because `nl-NL`'s words are.
    let downloads: std::collections::HashSet<String> = file
        .languages
        .iter()
        .filter(|l| l.download)
        .map(|l| l.stem.clone())
        .collect();
    file.languages
        .into_iter()
        .map(|raw| {
            let dictionary = raw.dictionary.unwrap_or_else(|| raw.stem.clone());
            Language {
                downloadable: raw.download || downloads.contains(&dictionary),
                dictionary,
                stem: raw.stem,
                id: raw.id,
                name: raw.name,
                english: raw.english,
                region: raw.region,
            }
        })
        .collect()
}

/// The catalog shipped in `data_dir`; empty when it is missing.
pub fn catalog(data_dir: &Path) -> Vec<Language> {
    std::fs::read_to_string(data_dir.join(CATALOG_FILE))
        .map(|text| parse_catalog(&text))
        .unwrap_or_default()
}

fn has_dictionary(root: &Path, stem: &str) -> bool {
    root.join("wordlists").join(format!("{stem}.fst")).is_file()
}

/// Which of the four the language is in. `roots` is [`super::pack_roots`].
pub fn dictionary_state(lang: &Language, data_dir: &Path, roots: &[PathBuf]) -> DictionaryState {
    if has_dictionary(data_dir, &lang.dictionary) {
        DictionaryState::Bundled
    } else if roots.iter().any(|r| has_dictionary(r, &lang.dictionary)) {
        DictionaryState::Installed
    } else if lang.downloadable {
        DictionaryState::Available
    } else {
        DictionaryState::LayoutOnly
    }
}

/// The root that holds `stem`'s dictionary: the data directory when the
/// words ship with the app, otherwise the first pack that has them.
pub(crate) fn dictionary_root<'a>(
    data_dir: &'a Path,
    roots: &'a [PathBuf],
    stem: &str,
) -> Option<&'a Path> {
    if has_dictionary(data_dir, stem) {
        return Some(data_dir);
    }
    roots
        .iter()
        .map(PathBuf::as_path)
        .find(|r| has_dictionary(r, stem))
}
