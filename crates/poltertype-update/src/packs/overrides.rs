//! Debug-build test hooks for the pack download.
//!
//! `POLTERTYPE_PACKS_URL` points the pack index at a local server and
//! `POLTERTYPE_PACKS_PUBKEY` (base64 ed25519) replaces the trusted key, so
//! the whole download path can be exercised without a published, signed
//! release. Release builds cannot be redirected.

use ed25519_dalek::VerifyingKey;

#[cfg(debug_assertions)]
pub(super) fn test_overrides() -> Option<(String, VerifyingKey)> {
    use base64::Engine;
    use base64::engine::general_purpose::STANDARD as BASE64;
    let url = std::env::var("POLTERTYPE_PACKS_URL").ok()?;
    let raw = BASE64
        .decode(std::env::var("POLTERTYPE_PACKS_PUBKEY").ok()?.trim())
        .ok()?;
    let key = VerifyingKey::from_bytes(raw.as_slice().try_into().ok()?).ok()?;
    Some((url, key))
}

#[cfg(not(debug_assertions))]
pub(super) fn test_overrides() -> Option<(String, VerifyingKey)> {
    None
}
