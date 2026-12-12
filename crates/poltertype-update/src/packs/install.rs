//! Downloading a pack, unpacking it, and taking it away again.

use std::fs::File;
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use flate2::read::GzDecoder;
use sha2::{Digest, Sha256};
use tracing::info;

use super::consts::{
    ALLOWED_URL_PREFIX, MAX_PACK_FILE_BYTES, PACK_FILE_SUFFIXES, REMOVED_MARKER_SUFFIX,
};
use super::overrides::test_overrides;
use super::types::{Pack, PackProgress};
use crate::consts::{DOWNLOAD_TIMEOUT_SECS, MANIFEST_TIMEOUT_SECS, USER_AGENT};
use crate::enums::UpdateError;

/// Bytes to download for `pack`.
pub fn pack_download_size(pack: &Pack) -> u64 {
    pack.files.iter().map(|f| f.size).sum()
}

/// A name that stays inside the `wordlists/` directory and belongs to
/// `stem`: `<stem>.fst`, `<stem>-surface.fst`, `<stem>-stop.txt`,
/// `<stem>-weak.txt`.
fn file_name_belongs_to(stem: &str, name: &str) -> bool {
    let stem_ok = !stem.is_empty()
        && stem
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    stem_ok
        && PACK_FILE_SUFFIXES
            .iter()
            .any(|suffix| name == format!("{stem}{suffix}"))
}

/// Whether the user removed this dictionary and has not asked for it since.
pub fn pack_was_removed(stem: &str, root: &Path) -> bool {
    removed_marker(root, stem).exists()
}

fn removed_marker(root: &Path, stem: &str) -> PathBuf {
    root.join("wordlists")
        .join(format!("{stem}{REMOVED_MARKER_SUFFIX}"))
}

/// The tray and the Settings window may fetch the same file at once; each
/// process writes its own temporary.
fn part_name(name: &str) -> String {
    format!("{name}.{}.part", std::process::id())
}

/// Download `pack` and unpack it under `root/wordlists/`.
///
/// Every file is hashed while it streams; a mismatch aborts and leaves
/// nothing behind. Files land under `.part` names and are renamed into
/// place only when the pack is complete, so a half-installed pack never
/// loads: the dictionary exists or it does not.
pub fn install_pack(
    stem: &str,
    pack: &Pack,
    root: &Path,
    on_progress: &mut dyn FnMut(PackProgress),
) -> Result<(), UpdateError> {
    let prefix = test_overrides()
        .and_then(|(url, _)| url.rsplit_once('/').map(|(base, _)| format!("{base}/")))
        .unwrap_or_else(|| ALLOWED_URL_PREFIX.to_owned());
    install_pack_from(stem, pack, root, &prefix, on_progress)
}

/// [`install_pack`] with the allowed URL prefix as a parameter, so tests
/// can serve a pack from localhost.
pub(crate) fn install_pack_from(
    stem: &str,
    pack: &Pack,
    root: &Path,
    allowed_prefix: &str,
    on_progress: &mut dyn FnMut(PackProgress),
) -> Result<(), UpdateError> {
    if pack.files.is_empty() || !pack.files.iter().any(|f| f.name == format!("{stem}.fst")) {
        return Err(UpdateError::InvalidPack(format!(
            "`{stem}` has no dictionary file"
        )));
    }
    for f in &pack.files {
        if !file_name_belongs_to(stem, &f.name) {
            return Err(UpdateError::InvalidPack(format!("file name `{}`", f.name)));
        }
        if !f.url.starts_with(allowed_prefix) {
            return Err(UpdateError::InvalidPack(format!("url `{}`", f.url)));
        }
        if f.size > MAX_PACK_FILE_BYTES {
            return Err(UpdateError::TooLarge(MAX_PACK_FILE_BYTES));
        }
    }

    let dir = root.join("wordlists");
    std::fs::create_dir_all(&dir)?;
    let total = pack_download_size(pack);
    let mut done = 0u64;
    on_progress(PackProgress { done, total });

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(MANIFEST_TIMEOUT_SECS))
        .timeout_read(Duration::from_secs(DOWNLOAD_TIMEOUT_SECS))
        .user_agent(USER_AGENT)
        .build();

    let mut staged: Vec<(PathBuf, PathBuf)> = Vec::new();
    let result = (|| -> Result<(), UpdateError> {
        for f in &pack.files {
            let part = dir.join(part_name(&f.name));
            let compressed = dir.join(part_name(&format!("{}.gz", f.name)));
            info!(file = %f.name, size = f.size, "downloading language pack file");
            let resp = agent.get(&f.url).call()?;
            let mut reader = resp.into_reader().take(MAX_PACK_FILE_BYTES + 1);
            let mut hasher = Sha256::new();
            let mut got = 0u64;
            {
                let mut out = BufWriter::new(File::create(&compressed)?);
                let mut buf = vec![0u8; 64 * 1024];
                loop {
                    let n = reader.read(&mut buf)?;
                    if n == 0 {
                        break;
                    }
                    got += n as u64;
                    if got > MAX_PACK_FILE_BYTES {
                        return Err(UpdateError::TooLarge(MAX_PACK_FILE_BYTES));
                    }
                    hasher.update(&buf[..n]);
                    out.write_all(&buf[..n])?;
                    done += n as u64;
                    on_progress(PackProgress { done, total });
                }
                out.flush()?;
            }
            let actual = crate::download::hex(&hasher.finalize());
            let expected = f.sha256.trim().to_ascii_lowercase();
            if actual != expected {
                return Err(UpdateError::ChecksumMismatch { expected, actual });
            }
            // Decompress with a hard ceiling: a small gzip can claim a
            // very large payload.
            let mut gz = GzDecoder::new(File::open(&compressed)?).take(MAX_PACK_FILE_BYTES + 1);
            let mut plain = 0u64;
            {
                let mut out = BufWriter::new(File::create(&part)?);
                let mut buf = vec![0u8; 64 * 1024];
                loop {
                    let n = gz.read(&mut buf)?;
                    if n == 0 {
                        break;
                    }
                    plain += n as u64;
                    if plain > MAX_PACK_FILE_BYTES {
                        return Err(UpdateError::TooLarge(MAX_PACK_FILE_BYTES));
                    }
                    out.write_all(&buf[..n])?;
                }
                out.flush()?;
            }
            let _ = std::fs::remove_file(&compressed);
            staged.push((part, dir.join(&f.name)));
        }
        Ok(())
    })();

    if let Err(e) = result {
        for (part, _) in &staged {
            let _ = std::fs::remove_file(part);
        }
        for f in &pack.files {
            let _ = std::fs::remove_file(dir.join(part_name(&f.name)));
            let _ = std::fs::remove_file(dir.join(part_name(&format!("{}.gz", f.name))));
        }
        return Err(e);
    }
    // The dictionary FST goes last: its presence is what the loader
    // treats as "installed", so everything it may want is already there.
    let main_fst = format!("{stem}.fst");
    staged.sort_by_key(|(_, dest)| {
        dest.file_name()
            .is_some_and(|n| n.to_string_lossy() == main_fst)
    });
    for (part, dest) in staged {
        std::fs::rename(part, dest)?;
    }
    let _ = std::fs::remove_file(removed_marker(root, stem));
    on_progress(PackProgress { done: total, total });
    info!(stem, "language pack installed");
    Ok(())
}

/// Delete an installed pack. Missing files are fine.
pub fn remove_pack(stem: &str, root: &Path) -> Result<(), UpdateError> {
    if !file_name_belongs_to(stem, &format!("{stem}.fst")) {
        return Err(UpdateError::InvalidPack(format!("stem `{stem}`")));
    }
    let dir = root.join("wordlists");
    // The loader keys on the dictionary FST, so it goes first.
    for suffix in PACK_FILE_SUFFIXES {
        match std::fs::remove_file(dir.join(format!("{stem}{suffix}"))) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
    }
    std::fs::create_dir_all(&dir)?;
    std::fs::write(removed_marker(root, stem), b"")?;
    Ok(())
}
