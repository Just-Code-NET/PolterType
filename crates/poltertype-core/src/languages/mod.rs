//! The language catalog at run time, and which dictionaries are on disk.
//!
//! `data/languages.toml` is shipped next to the layouts (`build.rs` copies
//! it). The Settings window lists languages from it, and asks this module
//! which of them can already detect words, which could after a download
//! and which only have a keyboard layout.

mod catalog;
mod consts;
mod enums;
mod packs;
mod types;

pub(crate) use catalog::dictionary_root;
pub use catalog::{catalog, dictionary_state, parse_catalog};
pub use consts::REGIONS;
pub use enums::{DictionaryState, Region};
pub use packs::{dev_pack_root, pack_roots, pack_stamp_path, packs_dir, touch_pack_stamp};
pub use types::Language;

#[cfg(test)]
mod tests;
