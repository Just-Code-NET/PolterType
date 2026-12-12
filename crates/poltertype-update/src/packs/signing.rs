//! The signed payload of `packs.json` and its verification.

use std::collections::BTreeMap;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use ed25519_dalek::Signature;

use super::consts::PACKS_PAYLOAD_HEADER;
use super::types::{PackFile, PackManifest};
use crate::enums::UpdateError;

fn push(out: &mut String, name: &str, value: &str) -> Result<(), UpdateError> {
    if value.contains('\n') || value.contains('\r') {
        return Err(UpdateError::UnsignablePayload(name.to_owned()));
    }
    out.push_str(name);
    out.push('=');
    out.push_str(value);
    out.push('\n');
    Ok(())
}

/// The bytes a `packs.json` signature covers: a flat rendering of the
/// fields that carry meaning, packs and files in name order — the same
/// scheme as the release manifest's, under its own header so a signature
/// can never be replayed from one document to the other.
pub fn packs_signing_payload(manifest: &PackManifest) -> Result<Vec<u8>, UpdateError> {
    let mut out = String::from(PACKS_PAYLOAD_HEADER);
    out.push('\n');
    push(&mut out, "schema", &manifest.schema.to_string())?;
    push(&mut out, "format", &manifest.format.to_string())?;
    let sorted: BTreeMap<_, _> = manifest.packs.iter().collect();
    for (stem, pack) in sorted {
        push(&mut out, "pack", stem)?;
        let mut files: Vec<&PackFile> = pack.files.iter().collect();
        files.sort_by(|a, b| a.name.cmp(&b.name));
        for f in files {
            push(&mut out, "file", &f.name)?;
            push(&mut out, "url", &f.url)?;
            push(&mut out, "sha256", &f.sha256)?;
            push(&mut out, "size", &f.size.to_string())?;
        }
    }
    Ok(out.into_bytes())
}

pub(crate) fn verify_packs_with(
    manifest: &PackManifest,
    key: &ed25519_dalek::VerifyingKey,
) -> Result<(), UpdateError> {
    let Some(encoded) = manifest.signature.as_deref() else {
        return Err(UpdateError::UnsignedManifest);
    };
    let raw = BASE64
        .decode(encoded.trim())
        .map_err(|e| UpdateError::BadSignature(e.to_string()))?;
    let bytes: [u8; 64] = raw
        .as_slice()
        .try_into()
        .map_err(|_| UpdateError::BadSignature(format!("{} bytes, want 64", raw.len())))?;
    key.verify_strict(
        &packs_signing_payload(manifest)?,
        &Signature::from_bytes(&bytes),
    )
    .map_err(|e| UpdateError::BadSignature(e.to_string()))
}
