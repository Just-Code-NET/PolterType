//! The jobs behind the Languages pane's buttons.
//!
//! The window is its own process and the tray is another, so a download
//! happens here and the tray is told by a stamp file (see
//! [`poltertype_core::languages::touch_pack_stamp`]); neither process
//! touches the other's memory.

use std::collections::HashMap;
use std::sync::Arc;

use iced::futures::StreamExt;
use iced::futures::channel::mpsc;
use iced::{Subscription, Task};
use poltertype_core::i18n::tr;
use poltertype_core::languages::{self, DictionaryState, Language};
use poltertype_update::{PackManifest, PackProgress, UpdateError};

use super::enums::PackEvent;
use crate::consts::CONFIG_WATCH_INTERVAL as PACK_STAMP_INTERVAL;
use crate::settings_ui::enums::Message;

/// The catalog, with the on-disk state of each dictionary, grouped the
/// way the pane draws it.
pub(in crate::settings_ui) fn states(
    catalog: &[Language],
    data_dir: &std::path::Path,
) -> HashMap<String, DictionaryState> {
    let roots = languages::pack_roots(data_dir);
    catalog
        .iter()
        .map(|l| {
            (
                l.stem.clone(),
                languages::dictionary_state(l, data_dir, &roots),
            )
        })
        .collect()
}

/// Tells the window when the installed packs change.
pub(in crate::settings_ui) fn watch() -> Subscription<Message> {
    Subscription::run(stamp_changes).map(|()| Message::PacksOnDiskChanged)
}

fn stamp_changes() -> mpsc::UnboundedReceiver<()> {
    let (tx, rx) = mpsc::unbounded();
    std::thread::spawn(move || {
        let read = || languages::pack_stamp_path().and_then(|p| std::fs::read(p).ok());
        let mut last = read();
        loop {
            std::thread::sleep(PACK_STAMP_INTERVAL);
            let now = read();
            if now != last {
                last = now;
                if tx.unbounded_send(()).is_err() {
                    break;
                }
            }
        }
    });
    rx
}

/// Ask GitHub for the pack index on a worker thread.
pub(in crate::settings_ui) fn load_index() -> Task<Message> {
    let (tx, rx) = iced::futures::channel::oneshot::channel();
    std::thread::spawn(move || {
        let _ = tx.send(
            poltertype_update::fetch_pack_manifest()
                .map(Arc::new)
                .map_err(|e| friendly(&e)),
        );
    });
    Task::perform(
        async move {
            rx.await
                .unwrap_or_else(|_| Err("the download task went away".to_owned()))
        },
        Message::PackIndexLoaded,
    )
}

/// Download and install one pack, reporting progress as it goes.
pub(in crate::settings_ui) fn install(stem: String, manifest: Arc<PackManifest>) -> Task<Message> {
    let Some(pack) = manifest.packs.get(&stem).cloned() else {
        return Task::done(Message::PackEvent(PackEvent::Done(
            stem,
            Err("this dictionary is not part of the current release".to_owned()),
        )));
    };
    let Some(root) = languages::packs_dir() else {
        return Task::done(Message::PackEvent(PackEvent::Done(
            stem,
            Err("no per-user data folder on this system".to_owned()),
        )));
    };
    let (tx, rx) = mpsc::unbounded::<PackEvent>();
    let name = stem.clone();
    std::thread::spawn(move || {
        // Whole percents only: the window repaints per message, and a
        // dictionary arrives in thousands of 64 KiB reads.
        let mut last_percent = u64::MAX;
        let progress_tx = tx.clone();
        let progress_name = name.clone();
        let outcome =
            poltertype_update::install_pack(&name, &pack, &root, &mut |p: PackProgress| {
                let percent = (p.done * 100).checked_div(p.total).unwrap_or(0);
                if percent != last_percent {
                    last_percent = percent;
                    let _ =
                        progress_tx.unbounded_send(PackEvent::Progress(progress_name.clone(), p));
                }
            });
        if outcome.is_ok() {
            // The tray reloads its dictionaries when this changes.
            let _ = languages::touch_pack_stamp();
        }
        let _ = tx.unbounded_send(PackEvent::Done(name, outcome.map_err(|e| friendly(&e))));
    });
    Task::run(rx.map(Message::PackEvent), |m| m)
}

/// Delete an installed pack and tell the tray.
pub(in crate::settings_ui) fn remove(stem: &str) -> Result<(), String> {
    let root = languages::packs_dir().ok_or("no per-user data folder on this system")?;
    poltertype_update::remove_pack(stem, &root).map_err(|e| friendly(&e))?;
    let _ = languages::touch_pack_stamp();
    Ok(())
}

/// Whole megabytes, rounded up, for a button label.
pub(in crate::settings_ui) fn megabytes(bytes: u64) -> u64 {
    bytes.div_ceil(1_048_576).max(1)
}

/// What to tell the user about a failed download. The detail — hashes,
/// signature bytes, status codes — goes to the log, where someone who
/// can act on it will look.
fn friendly(error: &UpdateError) -> String {
    tracing::warn!(%error, "language pack download failed");
    match error {
        UpdateError::ChecksumMismatch { .. } => tr(
            "languages.err_damaged",
            "The file arrived damaged. Try again.",
        )
        .to_owned(),
        UpdateError::BadSignature(_)
        | UpdateError::UnsignedManifest
        | UpdateError::TrustedKeyBroken(_) => tr(
            "languages.err_unverified",
            "The dictionary list could not be verified, so nothing was installed.",
        )
        .to_owned(),
        UpdateError::Network(_) => tr(
            "languages.err_network",
            "Could not reach GitHub. Check your connection and try again.",
        )
        .to_owned(),
        UpdateError::InvalidPack(_) | UpdateError::TooLarge(_) => tr(
            "languages.err_refused",
            "The download was refused as unsafe, so nothing was installed.",
        )
        .to_owned(),
        other => other.to_string(),
    }
}
