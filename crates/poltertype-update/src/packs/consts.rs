//! Endpoints and ceilings for language packs.

/// The signed pack index of this very release, beside its `latest.json`.
/// Pinned to the version rather than `latest`: a later release may change
/// [`PACK_FORMAT`], and an app that stays behind must keep its dictionaries.
pub const PACKS_URL: &str = concat!(
    "https://github.com/Just-Code-NET/PolterType/releases/download/v",
    env!("CARGO_PKG_VERSION"),
    "/packs.json"
);

/// Pack downloads may come from this release area and nowhere else. The
/// manifest is signed, so this is a second lock rather than the only one.
pub(super) const ALLOWED_URL_PREFIX: &str =
    "https://github.com/Just-Code-NET/PolterType/releases/download/";

/// Schema of `packs.json` this build can read.
pub(super) const SUPPORTED_PACKS_SCHEMA: u32 = 1;

/// On-disk dictionary format this build can load. Bumped when the `fst`
/// crate or the way build.rs writes the sets changes incompatibly; a pack
/// of another format is not offered, since it would load as garbage.
pub const PACK_FORMAT: u32 = 1;

/// First line of the signed payload; domain-separates it from the
/// release manifest's.
pub(super) const PACKS_PAYLOAD_HEADER: &str = "poltertype-packs-v1";

pub(super) const MAX_PACKS_MANIFEST_BYTES: u64 = 512 * 1024;

/// Per file, compressed and decompressed. The largest dictionary FST is a
/// few tens of MB; this is a ceiling against a runaway, not a budget.
pub(super) const MAX_PACK_FILE_BYTES: u64 = 192 * 1024 * 1024;

/// Marker beside the dictionaries for one the user took away, so the
/// automatic download does not bring it back.
pub(super) const REMOVED_MARKER_SUFFIX: &str = ".removed";

/// Suffixes of the files one dictionary may have.
pub(super) const PACK_FILE_SUFFIXES: [&str; 4] = [".fst", "-surface.fst", "-stop.txt", "-weak.txt"];
