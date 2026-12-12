//! Getting the pack index.

use std::collections::HashMap;
use std::io::Read;
use std::time::Duration;

use tracing::warn;

use super::consts::{MAX_PACKS_MANIFEST_BYTES, PACK_FORMAT, PACKS_URL, SUPPORTED_PACKS_SCHEMA};
use super::overrides::test_overrides;
use super::signing::verify_packs_with;
use super::types::PackManifest;
use crate::consts::{MANIFEST_TIMEOUT_SECS, USER_AGENT};
use crate::enums::UpdateError;

/// `GET` and authenticate the pack index.
///
/// Called for a missing dictionary of an OS keyboard and by the Languages
/// pane; sends nothing about the user — the same plain GET of a
/// static asset as the update check.
pub fn fetch_pack_manifest() -> Result<PackManifest, UpdateError> {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(MANIFEST_TIMEOUT_SECS))
        .user_agent(USER_AGENT)
        .build();
    let overrides = test_overrides();
    let url = overrides.as_ref().map_or(PACKS_URL, |(u, _)| u.as_str());
    let resp = agent.get(url).call()?;
    let mut body = String::new();
    resp.into_reader()
        .take(MAX_PACKS_MANIFEST_BYTES)
        .read_to_string(&mut body)?;
    let manifest: PackManifest = serde_json::from_str(&body)?;
    if manifest.schema > SUPPORTED_PACKS_SCHEMA {
        return Err(UpdateError::UnsupportedSchema {
            found: manifest.schema,
            supported: SUPPORTED_PACKS_SCHEMA,
        });
    }
    let key = match overrides {
        Some((_, key)) => key,
        None => crate::signature::trusted_key()?,
    };
    verify_packs_with(&manifest, &key)?;
    if manifest.format != PACK_FORMAT {
        // Packs built for another reader: offer none rather than load them.
        warn!(
            found = manifest.format,
            supported = PACK_FORMAT,
            "language packs are in a format this build cannot read"
        );
        return Ok(PackManifest {
            packs: HashMap::new(),
            ..manifest
        });
    }
    Ok(manifest)
}
