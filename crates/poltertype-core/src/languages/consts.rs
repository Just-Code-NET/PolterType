//! File names the language catalog and packs go by.

use super::enums::Region;

/// Name of the catalog inside the data directory.
pub(super) const CATALOG_FILE: &str = "languages.toml";

/// Written (touched) after a pack is installed or removed. The tray
/// watches it and reloads dictionaries without a restart.
pub(super) const STAMP_FILE: &str = "changed";

/// Every region, in the order the Settings list and the installer show them.
pub const REGIONS: [Region; 4] = [
    Region::Europe,
    Region::Americas,
    Region::Africa,
    Region::Asia,
];
