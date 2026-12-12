//! Finding plug-ins: the installed ones, plus whatever a developer is
//! working on. Three sources, in order of precedence:
//!
//! 1. **Installed** — per user first, `<user_root>/plugins/<id>/`
//!    (see [`user_root`]), then for the whole install,
//!    `<data_dir>/plugins/<id>/`. Both are put there by
//!    [`super::install`]; only the first is writable without root on a
//!    packaged or AppImage install, which is where a bought plug-in goes.
//! 2. **`POLTERTYPE_PLUGIN_PATH`** — a `PATH`-style list, honoured in
//!    every build. An explicit, visible way to run an uninstalled
//!    plug-in.
//! 3. **Sibling checkouts, debug builds only** — the directories next
//!    to this repository, so `cargo run` finds a plug-in being worked
//!    on. `debug_assertions`-only on purpose: it is the one source that
//!    runs a program nobody explicitly pointed at, and "a directory
//!    happened to be next to the checkout" is nowhere near reason
//!    enough to do that in something a user installed.
//!
//! An installed plug-in keeps its program in `bin/`; a checkout has it
//! in `target/debug/` or `target/release/`. [`resolve_exe`] looks in
//! all three, newest first among the build directories, so a rebuild is
//! picked up without copying anything.

use std::path::{Path, PathBuf};

use tracing::{debug, warn};

use super::consts::{EXTENSION_BIN_DIR, MANIFEST_NAME, PLUGIN_PATH_VAR, PLUGINS_DIR};
use super::enums::{PluginError, PluginKind};
use super::install::read_header;
use super::types::ExtensionManifest;
use super::validate::check_extension;

/// An extension that was found, checked, and can be run.
#[derive(Debug, Clone)]
pub struct DiscoveredExtension {
    pub id: String,
    pub name: String,
    pub version: String,
    /// The plug-in's own directory.
    pub dir: PathBuf,
    /// The program to run, already resolved to a file that exists.
    pub exe: PathBuf,
    pub manifest: ExtensionManifest,
    /// True when this came from a sibling checkout or
    /// `POLTERTYPE_PLUGIN_PATH` rather than from an install. Worth
    /// showing in the UI: it is running code that was never installed.
    pub development: bool,
}

/// Every extension available right now, sorted by id, one entry per id
/// (an installed plug-in wins over a checkout of the same id, so a
/// developer's copy never silently shadows what the user installed
/// unless they asked for it by putting it on the path).
pub fn extensions(data_dir: &Path) -> Vec<DiscoveredExtension> {
    let mut extra = path_dirs();
    extra.extend(sibling_dirs());
    let mut roots: Vec<PathBuf> = user_root().into_iter().collect();
    roots.push(data_dir.to_path_buf());
    extensions_in(&roots, &extra)
}

/// Where this user's own plug-ins are installed: the per-user data
/// directory (`~/.local/share/poltertype` on Linux), holding a
/// `plugins/` of the same shape as the install's. `None` when the OS
/// names no home for this user.
pub fn user_root() -> Option<PathBuf> {
    crate::settings::SettingsStore::project_dirs()
        .ok()
        .map(|d| d.data_local_dir().to_path_buf())
}

/// The same, with the development directories supplied rather than
/// discovered, so the precedence rules can be tested without touching
/// the environment — which this crate cannot do anyway: it forbids
/// `unsafe`, and `set_var` is unsafe.
pub fn extensions_from(data_dir: &Path, extra: &[PathBuf]) -> Vec<DiscoveredExtension> {
    extensions_in(&[data_dir.to_path_buf()], extra)
}

/// The same over several install roots, the earliest winning for an id.
pub fn extensions_in(roots: &[PathBuf], extra: &[PathBuf]) -> Vec<DiscoveredExtension> {
    let mut found: Vec<DiscoveredExtension> = Vec::new();

    for dir in roots.iter().flat_map(|r| installed_dirs(r)) {
        push_extension(&mut found, &dir, false);
    }
    for dir in extra {
        push_extension(&mut found, dir, true);
    }

    found.sort_by(|a, b| a.id.cmp(&b.id));
    found
}

fn push_extension(out: &mut Vec<DiscoveredExtension>, dir: &Path, development: bool) {
    match load(dir) {
        Ok(Some(mut ext)) => {
            ext.development = development;
            if out.iter().any(|e| e.id == ext.id) {
                debug!(id = %ext.id, "plug-in already found earlier; ignoring {}", dir.display());
                return;
            }
            debug!(id = %ext.id, development, path = %dir.display(), "extension available");
            out.push(ext);
        }
        Ok(None) => {}
        Err(e) => warn!("ignoring plug-in at {}: {e}", dir.display()),
    }
}

/// Read one directory as an extension. `Ok(None)` means "a valid
/// plug-in, but a data pack" — not something to complain about.
pub fn load(dir: &Path) -> Result<Option<DiscoveredExtension>, PluginError> {
    if !dir.join(MANIFEST_NAME).is_file() {
        return Ok(None);
    }
    let header = read_header(dir)?;
    if header.kind != PluginKind::Extension {
        return Ok(None);
    }
    check_extension(&header.extension)?;

    let exe = resolve_exe(dir, &header.extension.exe).ok_or_else(|| {
        PluginError::NoExecutable(format!(
            "{} declares {} but no built copy of it was found",
            MANIFEST_NAME, header.extension.exe
        ))
    })?;

    // The layout loader's view of the same file carries the identity.
    let identity = super::install::read_manifest(dir)?;
    Ok(Some(DiscoveredExtension {
        id: identity.id,
        name: identity.name,
        version: identity.version,
        dir: dir.to_path_buf(),
        exe,
        manifest: header.extension,
        development: false,
    }))
}

/// The declared program inside one directory, if it is there.
///
/// A manifest names its program with **no extension**, so one manifest
/// describes a plug-in on all three platforms. On Windows Cargo writes
/// `foo.exe`, and the bare `foo` matched no file — every extension was
/// invisible there until this fallback existed.
///
/// The suffix comes from `std::env::consts::EXE_SUFFIX`, a runtime
/// constant rather than a `cfg`, so this crate keeps its zero platform
/// conditionals.
pub(crate) fn exe_in(dir: &Path, name: &str) -> Option<PathBuf> {
    let candidate = |path: PathBuf| -> Option<PathBuf> {
        let Ok(meta) = std::fs::metadata(&path) else {
            return None;
        };
        if !meta.is_file() || meta.len() == 0 {
            return None;
        }
        // A damaged dentry can still pass `is_file()` while every open
        // returns `EINVAL`, which is what a tray spammed every fifteen
        // seconds looks like from here.
        std::fs::File::open(&path).ok()?;
        Some(path)
    };
    if let Some(plain) = candidate(dir.join(name)) {
        return Some(plain);
    }
    if std::env::consts::EXE_SUFFIX.is_empty() {
        return None;
    }
    candidate(dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX)))
}

/// Where the program actually is: installed under `bin/`, or built by
/// Cargo into `target/`. Newest wins between debug and release, so
/// whichever was built last is the one that runs. Each candidate is
/// resolved through [`exe_in`], so a platform that decorates executable
/// names finds them.
pub fn resolve_exe(dir: &Path, name: &str) -> Option<PathBuf> {
    if let Some(installed) = exe_in(&dir.join(EXTENSION_BIN_DIR), name) {
        return Some(installed);
    }
    let mut built: Vec<(std::time::SystemTime, PathBuf)> = ["debug", "release"]
        .iter()
        .filter_map(|profile| exe_in(&dir.join("target").join(profile), name))
        .filter_map(|p| {
            let when = std::fs::metadata(&p).ok()?.modified().ok()?;
            Some((when, p))
        })
        .collect();
    built.sort_by_key(|(when, _)| std::cmp::Reverse(*when));
    built.into_iter().next().map(|(_, p)| p)
}

/// Every directory a plug-in may be loaded from, installed ones first
/// — the same three sources [`extensions`] walks, for callers that want
/// what a plug-in *carries* rather than the program it runs.
pub fn plugin_dirs(data_dir: &Path) -> Vec<PathBuf> {
    let mut dirs = installed_dirs(data_dir);
    dirs.extend(path_dirs());
    dirs.extend(sibling_dirs());
    dirs
}

fn installed_dirs(data_dir: &Path) -> Vec<PathBuf> {
    let plugins = data_dir.join(PLUGINS_DIR);
    let Ok(entries) = std::fs::read_dir(&plugins) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
        .map(|e| e.path())
        .collect()
}

fn path_dirs() -> Vec<PathBuf> {
    let Some(raw) = std::env::var_os(PLUGIN_PATH_VAR) else {
        return Vec::new();
    };
    std::env::split_paths(&raw).filter(|p| p.is_dir()).collect()
}

/// Directories beside this checkout, in debug builds only.
///
/// The workspace root is found from `CARGO_MANIFEST_DIR`, which is
/// baked in at compile time — so this is empty in any binary that was
/// not built from a source tree that still exists.
fn sibling_dirs() -> Vec<PathBuf> {
    if !cfg!(debug_assertions) {
        return Vec::new();
    }
    // <crate>/crates/poltertype-core → <crate> → the directory holding
    // this repository and its siblings.
    let Some(workspace) = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .and_then(|p| p.parent())
    else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(workspace) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .filter(|p| p.join(MANIFEST_NAME).is_file())
        .collect()
}

#[cfg(test)]
mod tests;
