//! Which dictionaries the user's keyboards are missing.
//!
//! Only English ships in the installers; every other dictionary is a
//! language pack. A fresh install — or an update from a version that still
//! bundled them — would leave the user typing on keyboards the app cannot
//! judge, so the tray fetches these (see [`crate::pack_fetch`]).

use std::path::Path;

use poltertype_core::languages::{self, DictionaryState};
use poltertype_types::LayoutId;

/// Dictionary stems that `active` keyboards could have, that are not
/// installed, and that the user has not removed.
pub(crate) fn missing(active: &[LayoutId], data_dir: &Path, packs: Option<&Path>) -> Vec<String> {
    let catalog = languages::catalog(data_dir);
    let roots = languages::pack_roots(data_dir);
    let mut stems: Vec<String> = active
        .iter()
        .filter_map(|id| catalog.iter().find(|l| l.id == id.as_str()))
        .filter(|l| languages::dictionary_state(l, data_dir, &roots) == DictionaryState::Available)
        .map(|l| l.dictionary.clone())
        .filter(|stem| !packs.is_some_and(|p| poltertype_update::pack_was_removed(stem, p)))
        .collect();
    stems.sort();
    stems.dedup();
    stems
}

#[cfg(test)]
mod tests;
