//! Fetching the dictionaries the OS keyboards lack, in the background.
//!
//! Installed packs are announced through the same stamp file the Settings
//! window touches, so the config watcher does the telling.

use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result};
use poltertype_core::languages;
use poltertype_types::LayoutId;
use tao::event_loop::EventLoopProxy;
use tracing::{info, warn};

use crate::consts::{PACK_FAILURES_BEFORE_ASKING, PACK_RETRY_SECS};
use crate::enums::UserEvent;
use crate::language_offer;

/// Fetch what `keyboards` are missing. With `allowed` false (the user
/// switched off what the app does on the network by itself) nothing is
/// requested and the Languages pane is offered instead.
pub(crate) fn start(
    keyboards: Vec<LayoutId>,
    data_dir: PathBuf,
    allowed: bool,
    proxy: EventLoopProxy<UserEvent>,
) -> Result<()> {
    let Some(root) = languages::packs_dir() else {
        warn!("no per-user data folder; dictionaries cannot be installed");
        return Ok(());
    };
    let stems = language_offer::missing(&keyboards, &data_dir, Some(&root));
    if stems.is_empty() {
        return Ok(());
    }
    if !allowed {
        let _ = proxy.send_event(UserEvent::PacksUnavailable(stems));
        return Ok(());
    }
    info!(?stems, "fetching dictionaries for the user's keyboards");
    thread::Builder::new()
        .name("poltertype-pack-fetch".into())
        .spawn(move || run(&keyboards, &data_dir, &root, &proxy))
        .context("cannot start the dictionary download")?;
    Ok(())
}

fn run(keyboards: &[LayoutId], data_dir: &Path, root: &Path, proxy: &EventLoopProxy<UserEvent>) {
    for failures in 1.. {
        // Re-read each time: the Settings window installs and removes too.
        let stems = language_offer::missing(keyboards, data_dir, Some(root));
        if stems.is_empty() || fetch(&stems, root) {
            return;
        }
        if failures == PACK_FAILURES_BEFORE_ASKING
            && proxy
                .send_event(UserEvent::PacksUnavailable(stems))
                .is_err()
        {
            return;
        }
        thread::sleep(retry_delay(failures));
    }
}

/// One attempt at `stems`; `false` when it is worth another.
fn fetch(stems: &[String], root: &Path) -> bool {
    let manifest = match poltertype_update::fetch_pack_manifest() {
        Ok(manifest) => manifest,
        Err(e) => {
            warn!(%e, "could not get the dictionary index");
            return false;
        }
    };
    let mut complete = true;
    for stem in stems {
        let Some(pack) = manifest.packs.get(stem) else {
            warn!(stem, "this release publishes no such dictionary");
            continue;
        };
        match poltertype_update::install_pack(stem, pack, root, &mut |_| {}) {
            Ok(()) => {
                if let Err(e) = languages::touch_pack_stamp() {
                    warn!(%e, "could not announce the new dictionary");
                }
            }
            Err(e) => {
                warn!(stem, %e, "could not download the dictionary");
                complete = false;
            }
        }
    }
    complete
}

fn retry_delay(failures: usize) -> Duration {
    let index = failures.saturating_sub(1).min(PACK_RETRY_SECS.len() - 1);
    Duration::from_secs(PACK_RETRY_SECS[index])
}

#[cfg(test)]
mod tests;
