//! Data shapes: the raw TOML schema, the in-memory
//! [`LayoutMapping`], plug-in manifests, and loader options.

use std::collections::HashMap;
use std::path::Path;

use poltertype_detect::{LayoutDictionary, LayoutProfile, Script};
use poltertype_types::{LayoutId, WordKey, fold_lam_alef, lam_alef_pair};
use serde::Deserialize;
use tracing::warn;

use super::enums::LayoutLoadError;
use super::helpers::{derive_vowels, first_char, parse_scancode};

// ─── Raw TOML schema ─────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
struct LayoutToml {
    id: String,
    #[serde(default)]
    name: Option<String>,
    script: Script,
    keys: HashMap<String, KeyMapping>,
}

#[derive(Debug, Deserialize)]
struct KeyMapping {
    plain: String,
    #[serde(default)]
    shift: Option<String>,
}

// ─── In-memory representation ────────────────────────────────────────

#[derive(Clone)]
pub struct LayoutMapping {
    pub id: LayoutId,
    pub name: String,
    pub script: Script,
    /// scancode → (unshifted, shifted) characters.
    pub keys: HashMap<u32, (char, Option<char>)>,
    /// Pre-computed lower-case vowel set, for the detector profile.
    pub vowels: Vec<char>,
    /// Per-layout dictionary (compact FST + optional user-overlay).
    /// `None` means we have no dictionary for this layout — the
    /// detector falls through to plausibility-only.
    pub dictionary: Option<LayoutDictionary>,
}

impl std::fmt::Debug for LayoutMapping {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LayoutMapping")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("script", &self.script)
            .field("keys_n", &self.keys.len())
            .field("dictionary_present", &self.dictionary.is_some())
            .finish()
    }
}

impl LayoutMapping {
    pub fn from_toml_str(input: &str) -> Result<Self, LayoutLoadError> {
        Self::from_parts(input, None)
    }

    /// Parse the layout TOML; bind an optional dictionary (FST blob +
    /// user overlay) to the resulting mapping.
    pub fn from_parts(
        toml_input: &str,
        dictionary: Option<LayoutDictionary>,
    ) -> Result<Self, LayoutLoadError> {
        let raw: LayoutToml = toml::from_str(toml_input)?;
        let id = LayoutId::new(raw.id);
        let name = raw.name.unwrap_or_else(|| id.as_str().to_owned());
        let script = raw.script;

        let mut keys = HashMap::with_capacity(raw.keys.len());
        for (k, v) in raw.keys {
            let Some(scancode) = parse_scancode(&k) else {
                warn!(key = %k, layout = %id, "ignoring unparseable scancode");
                continue;
            };
            let plain = first_char(&v.plain);
            let shift = v.shift.as_deref().and_then(first_char);
            if let Some(plain) = plain {
                keys.insert(scancode, (plain, shift));
            }
        }

        let vowels = derive_vowels(&id, script);

        Ok(Self {
            id,
            name,
            script,
            keys,
            vowels,
            dictionary,
        })
    }

    /// Translate a single keystroke to the character produced under
    /// this layout, if known.
    ///
    /// Caps Lock is applied the way xkb applies it, which is not
    /// "another Shift": on a letter it selects the shifted level and
    /// a held Shift then cancels it back to the base one; on digits
    /// and punctuation it does nothing at all. Folding it into
    /// `shift` at the listener made `1` under Caps Lock read as `!`.
    pub fn translate_key(&self, key: WordKey) -> Option<char> {
        let (plain, shifted) = self.keys.get(&key.scancode)?;
        let caps_applies = key.caps && plain.is_alphabetic();
        if key.shift ^ caps_applies {
            Some(shifted.unwrap_or(*plain))
        } else {
            Some(*plain)
        }
    }

    /// How many of these keystrokes put two code points on screen, each
    /// taking a second Backspace: a text field deletes `لا` a code point at
    /// a time, and a count of keys alone leaves a word's head behind.
    pub fn extra_backspaces(&self, keys: impl IntoIterator<Item = (u32, bool)>) -> usize {
        keys.into_iter()
            .filter(|&(scancode, shift)| {
                self.translate_key(WordKey {
                    scancode,
                    shift,
                    caps: false,
                    timestamp_ms: 0,
                })
                .is_some_and(|c| lam_alef_pair(c).is_some())
            })
            .count()
    }

    /// Reverse lookup: which physical key and shift state produces `ch`
    /// under this layout? Used by the suggestion-accept path to type a
    /// replacement as scancodes. Linear over the ~48-key table, a
    /// handful of times per accepted word; an unshifted match wins.
    ///
    /// Ties break on the lowest scancode: a real keyboard carries the
    /// same character on two keys often enough (en-US has `\` on both
    /// `0x2B` and the ISO `0x56`), and iterating the `HashMap` would
    /// pick a different one run to run.
    pub fn key_for_char(&self, ch: char) -> Option<(u32, bool)> {
        let mut plain_hit: Option<u32> = None;
        let mut shifted_hit: Option<u32> = None;
        for (&sc, &(plain, shift)) in &self.keys {
            if plain == ch {
                plain_hit = Some(plain_hit.map_or(sc, |best| best.min(sc)));
            } else if shift == Some(ch) {
                shifted_hit = Some(shifted_hit.map_or(sc, |best| best.min(sc)));
            }
        }
        plain_hit
            .map(|sc| (sc, false))
            .or(shifted_hit.map(|sc| (sc, true)))
    }

    /// Which physical key and **Shift state** to press to make `ch`
    /// appear, given whether Caps Lock is latched right now.
    ///
    /// [`Self::key_for_char`] answers in rendering terms — the level
    /// the character sits on. Pressing that as a modifier while the
    /// lock is on types the opposite case, because xkb applies the
    /// lock a second time on the way out.
    pub fn press_for_char(&self, ch: char, caps_on: bool) -> Option<(u32, bool)> {
        let (scancode, level_shift) = self.key_for_char(ch)?;
        let caps_applies = caps_on
            && self
                .keys
                .get(&scancode)
                .is_some_and(|(plain, _)| plain.is_alphabetic());
        Some((scancode, level_shift ^ caps_applies))
    }

    /// Translate an entire word buffer into a string under this layout.
    /// Untranslatable keystrokes are dropped silently.
    pub fn translate_buffer(&self, keys: &[WordKey]) -> String {
        let mut out = String::with_capacity(keys.len());
        for &k in keys {
            if let Some(c) = self.translate_key(k) {
                out.push(c);
            }
        }
        out
    }

    /// Re-render `text` as if the same keys had been pressed under
    /// `to` — the word-level correction generalised to arbitrary text,
    /// for converting a *selection* (issue #32).
    ///
    /// A character this layout does not carry is passed through
    /// unchanged rather than dropped: a selection is prose, not a word
    /// buffer, and it holds spaces, newlines and punctuation that live
    /// on neither layout. Dropping them would silently reflow the
    /// user's text while claiming to have changed its layout.
    ///
    /// `None` when nothing at all changed, which is the caller's cue
    /// that this selection was not wrong-layout text and should be put
    /// back untouched — and also when the text holds no letter this
    /// layout owns, for the reason below.
    pub fn transliterate_to(&self, text: &str, to: &Self) -> Option<String> {
        // At least one letter of this layout's own alphabet, or the
        // text was not typed under this layout and mapping it would
        // only corrupt it. The failure this prevents is one-way:
        // convert `проверяю` (ru→en) and you get `ghjdthz.` — the `ю`
        // correctly came out as `.` through its key. Press the hotkey
        // again with Russian still active and the Latin letters pass
        // through untouched (ru produces none of them), but `.` DOES
        // exist on ru — on its own key — so it alone gets "converted",
        // to `/`. The period's link to the `ю` key is gone, and no
        // later pass brings the letter back: every character that
        // sits on different punctuation across the two layouts drifts
        // like this, one wrong-direction press at a time. Letters
        // survive such a press; punctuation must not travel without
        // them.
        if !text
            .chars()
            .any(|ch| ch.is_alphabetic() && self.key_for_char(ch).is_some())
        {
            return None;
        }
        let mut out = String::with_capacity(text.len());
        let mut changed = false;
        // Where a key types `لا` whole, that pair came off that key: read
        // apart it would turn `b` into `gh`. A pair typed on the two keys
        // reads the same on screen and loses here; it is the rarer one.
        let folded = self.fold_pairs(text);
        for ch in folded.chars() {
            let mapped = self.key_for_char(ch).and_then(|(scancode, shift)| {
                to.translate_key(WordKey {
                    scancode,
                    shift,
                    // The lock is a property of the keyboard right now,
                    // not of text that was typed at some point in the
                    // past. Shift comes from the character's own level.
                    caps: false,
                    timestamp_ms: 0,
                })
            });
            match mapped {
                Some(c) => {
                    changed |= c != ch;
                    // Pasted text should read as the keyboard would have
                    // typed it, not as the form our table stands in with.
                    match lam_alef_pair(c) {
                        Some(pair) => out.extend(pair),
                        None => out.push(c),
                    }
                }
                None => out.push(ch),
            }
        }
        changed.then_some(out)
    }

    /// `text` with each lam-alef pair folded, where this layout has the key.
    fn fold_pairs(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut chars = text.chars().peekable();
        while let Some(ch) = chars.next() {
            let form = chars.peek().and_then(|&next| {
                let unit = |c: char| u16::try_from(u32::from(c)).ok();
                fold_lam_alef(&[unit(ch)?, unit(next)?]).filter(|&f| self.key_for_char(f).is_some())
            });
            match form {
                Some(form) => {
                    chars.next();
                    out.push(form);
                }
                None => out.push(ch),
            }
        }
        out
    }

    /// Build the [`LayoutProfile`] used by the detector pipeline.
    pub fn detector_profile(&self) -> LayoutProfile {
        LayoutProfile::new(self.id.clone(), self.script, self.vowels.iter().copied())
    }
}

/// Manifest schema for a plug-in language pack. Lives at
/// `<data_dir>/plugins/<dir-name>/manifest.toml`. Mirrors the contract
/// documented in `docs/DATA_LAYOUT.md`.
///
/// Every field is `#[serde(default)]`, so a manifest written for a
/// newer schema still parses here.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PluginManifest {
    /// Pack identifier (NOT a layout id — it's the pack's own name,
    /// for log messages and conflict diagnostics).
    pub id: String,
    /// Human-readable display name.
    pub name: String,
    /// Pack version string. Free-form; we don't enforce semver yet.
    pub version: String,
    /// Optional self-declared layouts. Currently only used for log
    /// output; the loader actually enumerates the pack's
    /// `layout-mappings/` directory regardless.
    #[serde(default)]
    pub supported_layouts: Vec<String>,
}

/// Configuration for [`LayoutDb::load`].
#[derive(Debug, Clone, Default)]
pub struct LoadOptions<'a> {
    /// Directory holding the bundled `layout-mappings/` and
    /// `wordlists/` trees. `None` → resolve via [`crate::data_dir`].
    pub data_dir: Option<&'a Path>,
    /// If `Some(list)`, only load layouts whose id is in `list`.
    /// `None` loads every bundled stem (used by tests and as a
    /// fail-open fallback when the OS query for active layouts
    /// fails).
    pub active_filter: Option<&'a [LayoutId]>,
    /// `<config-dir>/poltertype/layouts/` — user-supplied TOMLs.
    pub user_layout_dir: Option<&'a Path>,
    /// `<config-dir>/poltertype/wordlists/` — user wordlist overlays.
    pub user_wordlist_dir: Option<&'a Path>,
    /// What the OS says the user's keyboards actually produce —
    /// typically `LayoutSwitcher::describe_keymaps()`. Each entry
    /// replaces the key table of the layout it names, because a
    /// [`LayoutId`] is a language and a language is not a keyboard.
    /// `None` (or an empty slice) leaves the bundled tables alone.
    /// See [`super::os_keymap`].
    pub os_keymaps: Option<&'a [poltertype_types::OsKeymap]>,
    /// Directories that may hold a `wordlists/` tree besides the data
    /// directory — downloaded language packs. See
    /// [`crate::languages::pack_roots`]. Empty: only bundled dictionaries.
    pub pack_roots: &'a [std::path::PathBuf],
}

/// One language the data directory ships: the layout TOML to read and
/// the wordlist stem behind it.
///
/// `dictionary` is `None` for a layout that ships without words, and is
/// a *different* stem when a regional keyboard shares its language's
/// dictionary (`fr-CA` reads `fr_fr`).
#[derive(Debug, Clone, Copy)]
pub struct BundledLanguage {
    pub stem: &'static str,
    pub dictionary: Option<&'static str>,
}
