//! Where downloaded language packs live, and the stamp that announces a change.

use std::path::{Path, PathBuf};

use super::consts::STAMP_FILE;

/// `<data-local-dir>/poltertype/packs` — where downloaded language packs
/// live. Per user, so installing one needs no elevation.
pub fn packs_dir() -> Option<PathBuf> {
    crate::settings::SettingsStore::project_dirs()
        .ok()
        .map(|dirs| dirs.data_local_dir().join("packs"))
}

/// The `packs/` that `build.rs` writes beside `data/` in a development
/// tree (`target/dist/{data,packs}`), when there is one. An installed copy
/// has no such sibling, so this is how a plain `cargo run` or `cargo test`
/// still finds the dictionaries that installers no longer carry.
pub fn dev_pack_root(data_dir: &Path) -> Option<PathBuf> {
    let dev = data_dir.parent()?.join("packs");
    dev.join("wordlists").is_dir().then_some(dev)
}

/// Every directory that may hold a `wordlists/` tree besides the data
/// directory: the user's packs, then the development tree's.
pub fn pack_roots(data_dir: &Path) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(user) = packs_dir() {
        roots.push(user);
    }
    if let Some(dev) = dev_pack_root(data_dir) {
        if !roots.contains(&dev) {
            roots.push(dev);
        }
    }
    roots
}

/// File whose modification time tells the tray a pack came or went.
pub fn pack_stamp_path() -> Option<PathBuf> {
    packs_dir().map(|d| d.join(STAMP_FILE))
}

/// Record that the installed packs changed.
pub fn touch_pack_stamp() -> std::io::Result<()> {
    let Some(path) = pack_stamp_path() else {
        return Ok(());
    };
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos().to_string())
        .unwrap_or_default();
    std::fs::write(path, nanos)
}
