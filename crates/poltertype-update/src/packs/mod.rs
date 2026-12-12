//! Language packs: dictionaries the installers do not carry.
//!
//! A pack is the handful of files one dictionary needs (`nl_nl.fst`, its
//! surface-form FST, stop and weak lists). They are published as assets of
//! the GitHub release, gzip-compressed, and described by a signed
//! `packs.json` — a second manifest, not a section of `latest.json`:
//! the signed payload of `latest.json` is part of every installed
//! version's contract, and widening it would make every older app reject
//! the next release.
//!
//! The callers decide *when* — the tray for the keyboards the OS reports,
//! the Languages pane for whatever the user presses; this module decides what is trustworthy: the manifest
//! must verify against the compiled-in key, every file must hash to what
//! the manifest says, and every name and URL is checked before a byte is
//! written. `docs/LANGUAGE_PACKS.md` has the whole story.

mod consts;
mod fetch;
mod install;
mod overrides;
mod signing;
mod types;

pub use consts::{PACK_FORMAT, PACKS_URL};
pub use fetch::fetch_pack_manifest;
pub use install::{install_pack, pack_download_size, pack_was_removed, remove_pack};
pub use signing::packs_signing_payload;
pub use types::{Pack, PackFile, PackManifest, PackProgress};

#[cfg(test)]
mod tests;
