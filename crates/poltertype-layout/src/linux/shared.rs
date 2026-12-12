//! Shared XKB-code ↔ BCP-47 translation table for every Linux
//! backend. All Linux ecosystems (xkb, GNOME, KDE, IBus, Fcitx,
//! Hyprland) ultimately speak XKB short codes; we present BCP-47 to
//! the rest of poltertype.
//!
//! Keep extending this table as new layouts ship — adding an entry
//! here makes every Linux backend understand the new layout for free.

#![allow(dead_code)] // each backend uses a subset of these.

use crate::LayoutId;
use std::path::PathBuf;

/// Pure-PATH lookup for a binary. We avoid the "run `foo --version`
/// and check exit status" trick because not every CLI we care about
/// has a working `--version` flag — Hyprland's `hyprctl` for example
/// prints its usage and exits 1 when given an unrecognised flag, so
/// the trick produces a false negative on a perfectly usable binary.
pub fn which(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

pub fn cmd_exists(name: &str) -> bool {
    which(name).is_some()
}

/// xkb layout code → catalog id. Generated from `data/languages.toml`
/// (the base code of each row's `xkb`); `tests::every_catalog_language_round_trips`
/// keeps it honest. Several languages share a code (`ch`, `za`, `es`):
/// the code names a keyboard, not a language, and the first row wins.
pub fn xkb_to_bcp47(code: &str) -> Option<&'static str> {
    Some(match code {
        "ua" => "uk-UA",
        "ru" => "ru-RU",
        "gb" => "en-GB",
        "de" => "de-DE",
        "fr" => "fr-FR",
        "es" => "es-ES",
        "it" => "it-IT",
        "pt" => "pt-PT",
        "pl" => "pl-PL",
        "cz" => "cs-CZ",
        "bg" => "bg-BG",
        "gr" => "el-GR",
        "tr" => "tr-TR",
        "nl" => "nl-NL",
        "be" => "nl-BE",
        "se" => "sv-SE",
        "dk" => "da-DK",
        "no" => "nb-NO",
        "fi" => "fi-FI",
        "is" => "is-IS",
        "ro" => "ro-RO",
        "hu" => "hu-HU",
        "sk" => "sk-SK",
        "si" => "sl-SI",
        "hr" => "hr-HR",
        "rs" => "sr-RS",
        "ba" => "bs-BA",
        "mk" => "mk-MK",
        "al" => "sq-AL",
        "lt" => "lt-LT",
        "lv" => "lv-LV",
        "ee" => "et-EE",
        "by" => "be-BY",
        "ie" => "ga-IE",
        "mt" => "mt-MT",
        "ch" => "de-CH",
        "ge" => "ka-GE",
        "am" => "hy-AM",
        "az" => "az-AZ",
        "us" => "en-US",
        "ca" => "fr-CA",
        "latam" => "es-MX",
        "br" => "pt-BR",
        "za" => "af-ZA",
        "ke" => "sw-KE",
        "et" => "am-ET",
        "il" => "he-IL",
        "ara" => "ar",
        "ir" => "fa-IR",
        "kz" => "kk-KZ",
        "mn" => "mn-MN",
        "in" => "hi-IN",
        "th" => "th-TH",
        "vn" => "vi-VN",
        "jp" => "ja-JP",
        "kr" => "ko-KR",
        _ => return None,
    })
}

/// [`xkb_to_bcp47`] when the session also says which **variant** of the
/// layout is in use. A few catalog languages differ from their sibling only
/// by a variant — `ch(fr)` is Swiss French and `ch` Swiss German, `ca(eng)`
/// Canadian English and `ca` Canadian French — and a dictionary is per
/// language, so the sibling's would judge the wrong words.
pub fn xkb_variant_to_bcp47(code: &str, variant: &str) -> Option<&'static str> {
    match (code, variant) {
        ("ch", "fr") => Some("fr-CH"),
        ("es", "cat") => Some("ca-ES"),
        ("ca", "eng") => Some("en-CA"),
        _ => xkb_to_bcp47(code),
    }
}

/// Catalog id → the xkb layout code to ask the session for.
pub fn bcp47_to_xkb(bcp: &str) -> Option<&'static str> {
    Some(match bcp {
        "uk-UA" => "ua",
        "ru-RU" => "ru",
        "en-GB" => "gb",
        "de-DE" => "de",
        "fr-FR" => "fr",
        "es-ES" => "es",
        "it-IT" => "it",
        "pt-PT" => "pt",
        "pl-PL" => "pl",
        "cs-CZ" => "cz",
        "bg-BG" => "bg",
        "el-GR" => "gr",
        "tr-TR" => "tr",
        "nl-NL" => "nl",
        "nl-BE" => "be",
        "sv-SE" => "se",
        "da-DK" => "dk",
        "nb-NO" => "no",
        "fi-FI" => "fi",
        "is-IS" => "is",
        "ro-RO" => "ro",
        "hu-HU" => "hu",
        "sk-SK" => "sk",
        "sl-SI" => "si",
        "hr-HR" => "hr",
        "sr-RS" => "rs",
        "bs-BA" => "ba",
        "mk-MK" => "mk",
        "sq-AL" => "al",
        "lt-LT" => "lt",
        "lv-LV" => "lv",
        "et-EE" => "ee",
        "be-BY" => "by",
        "ca-ES" => "es",
        "gl-ES" => "es",
        "eu-ES" => "es",
        "ga-IE" => "ie",
        "cy-GB" => "gb",
        "mt-MT" => "mt",
        "de-CH" => "ch",
        "fr-CH" => "ch",
        "fr-BE" => "be",
        "ka-GE" => "ge",
        "hy-AM" => "am",
        "az-AZ" => "az",
        "en-US" => "us",
        "en-CA" => "ca",
        "fr-CA" => "ca",
        "es-MX" => "latam",
        "pt-BR" => "br",
        "af-ZA" => "za",
        "zu-ZA" => "za",
        "sw-KE" => "ke",
        "am-ET" => "et",
        "he-IL" => "il",
        "ar" => "ara",
        "fa-IR" => "ir",
        "kk-KZ" => "kz",
        "mn-MN" => "mn",
        "hi-IN" => "in",
        "th-TH" => "th",
        "vi-VN" => "vn",
        "id-ID" => "us",
        "ja-JP" => "jp",
        "ko-KR" => "kr",
        _ => return None,
    })
}

/// A compositor's pretty keymap description (`"English (US)"`,
/// `"Ukrainian"`) as a BCP-47 [`LayoutId`].
///
/// Hyprland's `active keymap` and sway's `xkb_layout_names` both speak
/// this dialect rather than xkb short codes, so the mapping lives here
/// rather than in either of them.
pub(crate) fn keymap_to_layout(name: &str) -> LayoutId {
    let xkb = name_to_xkb_code(name);
    let bcp = xkb_to_bcp47(&xkb).map(str::to_owned).unwrap_or(xkb);
    LayoutId::new(bcp)
}

/// `"English (US)" → "us"`. There is no full table to consult, so this
/// is a best-effort guess over the descriptions we have seen.
pub(crate) fn name_to_xkb_code(name: &str) -> String {
    let lower = name.to_lowercase();
    match lower.as_str() {
        s if s.contains("ukrain") => "ua".into(),
        s if s.contains("english (uk")
            || s.contains("english (british")
            || s.contains("english (united kingdom")
            || s == "gb"
            || s == "uk" =>
        {
            "gb".into()
        }
        // `us` must be an exact match, not a substring — "Russian"
        // and "Belarusian" both contain the letters "us", and the
        // broad check made every Russian keymap resolve to en-US.
        s if s.contains("english") || s == "us" => "us".into(),
        s if s.contains("russian") => "ru".into(),
        s if s.contains("german (switzerland") || s.contains("swiss") => "ch".into(),
        s if s.contains("german") => "de".into(),
        s if s.contains("french (canada") || s.contains("canadian") => "ca".into(),
        s if s.contains("french") => "fr".into(),
        // Every language we bundle a wordlist for must resolve here, or
        // the moment the user switches to it the engine sees an unknown
        // current layout: empty renders, phantom re-corrections.
        s if s.contains("latin american") || s.contains("spanish (latin") => "latam".into(),
        s if s.contains("spanish") => "es".into(),
        s if s.contains("polish") => "pl".into(),
        s if s.contains("czech") => "cz".into(),
        s if s.contains("greek") => "gr".into(),
        s if s.contains("hebrew") => "il".into(),
        s if s.contains("turkish") => "tr".into(),
        s if s.contains("bulgarian") => "bg".into(),
        s if s.contains("italian") => "it".into(),
        s if s.contains("portuguese (brazil") => "br".into(),
        s if s.contains("portuguese") => "pt".into(),
        s if s.contains("arabic") => "ara".into(),
        s if s.contains("dutch") => "nl".into(),
        s if s.contains("swedish") => "se".into(),
        s if s.contains("danish") => "dk".into(),
        s if s.contains("norwegian") => "no".into(),
        s if s.contains("finnish") => "fi".into(),
        s if s.contains("icelandic") => "is".into(),
        s if s.contains("romanian") => "ro".into(),
        s if s.contains("hungarian") => "hu".into(),
        s if s.contains("slovak") => "sk".into(),
        s if s.contains("slovenian") => "si".into(),
        s if s.contains("croatian") => "hr".into(),
        s if s.contains("serbian") => "rs".into(),
        s if s.contains("bosnian") => "ba".into(),
        s if s.contains("macedonian") => "mk".into(),
        s if s.contains("albanian") => "al".into(),
        s if s.contains("lithuanian") => "lt".into(),
        s if s.contains("latvian") => "lv".into(),
        s if s.contains("estonian") => "ee".into(),
        s if s.contains("belarusian") => "by".into(),
        s if s.contains("irish") => "ie".into(),
        s if s.contains("maltese") => "mt".into(),
        s if s.contains("georgian") => "ge".into(),
        s if s.contains("armenian") => "am".into(),
        s if s.contains("azerbaijani") => "az".into(),
        s if s.contains("kazakh") => "kz".into(),
        s if s.contains("mongolian") => "mn".into(),
        s if s.contains("persian") => "ir".into(),
        s if s.contains("hindi") => "in".into(),
        s if s.contains("thai") => "th".into(),
        s if s.contains("vietnamese") => "vn".into(),
        s if s.contains("afrikaans") => "za".into(),
        s if s.contains("swahili") => "ke".into(),
        s if s.contains("amharic") => "et".into(),
        _ => name.to_owned(),
    }
}

/// Every variable a session announces its input method in. `XMODIFIERS`
/// is the X11-era one every toolkit still reads; the other two are how
/// GTK and Qt are told directly.
const IM_VARS: [&str; 3] = ["XMODIFIERS", "GTK_IM_MODULE", "QT_IM_MODULE"];

/// Is `name` the input method **this session actually uses**?
///
/// Running is not the same as chosen. Ubuntu installs fcitx5 with
/// language support and starts it at login, so `fcitx5-remote -t 1`
/// exits 0 on a desktop where fcitx owns nothing — and the backend then
/// reports whatever single keyboard engine it happens to hold, which is
/// enough to win the probe ahead of the X11 backend that would have
/// worked. Measured across the desktop matrix, 2026-08-24: eleven
/// sessions with every one of these variables empty and fcitx5 running.
///
/// A session that has genuinely adopted one says so: `XMODIFIERS=@im=fcitx`.
pub(crate) fn session_uses_input_method(name: &str) -> bool {
    IM_VARS
        .iter()
        .filter_map(|var| std::env::var(var).ok())
        .any(|value| value_names_im(&value, name))
}

/// `@im=fcitx`, or a bare `fcitx` in `GTK_IM_MODULE`. Matched whole so
/// `fcitx` and `ibus` can never claim each other, and the `5` suffix is
/// accepted because both spellings are in the wild.
fn value_names_im(value: &str, name: &str) -> bool {
    let token = value.rsplit("@im=").next().unwrap_or_default().trim();
    let matches = |candidate: &str| {
        candidate.eq_ignore_ascii_case(name) || candidate.eq_ignore_ascii_case(&format!("{name}5"))
    };
    matches(token) || matches(value.trim())
}

#[cfg(test)]
mod im_tests {
    use super::*;

    #[test]
    fn an_input_method_is_named_by_the_session_or_not_at_all() {
        assert!(value_names_im("@im=fcitx", "fcitx"));
        assert!(value_names_im("@im=fcitx5", "fcitx"));
        assert!(value_names_im("fcitx", "fcitx"));
        assert!(value_names_im("@im=ibus", "ibus"));
        assert!(value_names_im("ibus", "ibus"));

        assert!(!value_names_im("@im=ibus", "fcitx"));
        assert!(!value_names_im("@im=fcitx", "ibus"));
        // The measured case: fcitx5 running, nothing pointing at it.
        assert!(!value_names_im("", "fcitx"));
        assert!(!value_names_im("@im=none", "fcitx"));
        assert!(!value_names_im("gtk-im-context-simple", "ibus"));
    }
}

#[cfg(test)]
mod catalog_tests {
    use super::*;

    /// `(id, xkb base code)` of every catalog row. The catalog is one
    /// inline table per line, so a field scan is enough and keeps a TOML
    /// parser out of this crate's dependencies.
    fn catalog() -> Vec<(String, String)> {
        let text = include_str!("../../../../data/languages.toml");
        let field = |line: &str, key: &str| -> String {
            let needle = format!("{key} = \"");
            line.find(&needle)
                .and_then(|at| {
                    let rest = &line[at + needle.len()..];
                    rest.find('"').map(|end| rest[..end].to_owned())
                })
                .unwrap_or_default()
        };
        text.lines()
            .filter(|l| l.trim_start().starts_with("{ stem"))
            .map(|l| {
                let xkb = field(l, "xkb");
                let base = xkb.split('(').next().unwrap_or_default().to_owned();
                (field(l, "id"), base)
            })
            .collect()
    }

    #[test]
    fn a_variant_picks_the_sibling_and_an_unknown_one_keeps_the_base() {
        assert_eq!(xkb_variant_to_bcp47("ch", "fr"), Some("fr-CH"));
        assert_eq!(xkb_variant_to_bcp47("ch", ""), Some("de-CH"));
        assert_eq!(xkb_variant_to_bcp47("ca", "eng"), Some("en-CA"));
        assert_eq!(xkb_variant_to_bcp47("ca", "multix"), Some("fr-CA"));
        assert_eq!(xkb_variant_to_bcp47("us", "dvorak"), Some("en-US"));
        assert_eq!(xkb_variant_to_bcp47("zz", "fr"), None);
    }

    #[test]
    fn every_catalog_language_has_an_xkb_code_and_the_code_names_a_catalog_language() {
        let rows = catalog();
        assert!(
            rows.len() > 50,
            "catalog scan found only {} rows",
            rows.len()
        );
        for (id, code) in &rows {
            assert_eq!(bcp47_to_xkb(id), Some(code.as_str()), "{id} → xkb");
            let back = xkb_to_bcp47(code).unwrap_or_default();
            assert!(
                rows.iter().any(|(other, c)| other == back && c == code),
                "xkb `{code}` resolves to `{back}`, which is not a catalog language on that code"
            );
        }
    }
}
