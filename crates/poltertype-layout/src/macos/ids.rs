//! Reading a TIS source's raw `InputSourceID` and translating it to
//! and from BCP-47.
//!
//! The two translation tables are deliberately not maintained as
//! inverses of each other — see [`bcp47_to_tis_id`] for why.

use core_foundation::base::TCFType;
use core_foundation::string::{CFString, CFStringRef};

use crate::LayoutId;

use super::{TISGetInputSourceProperty, TISInputSourceRef, kTISPropertyInputSourceID};

pub(super) unsafe fn source_id_string(src: TISInputSourceRef) -> Option<String> {
    let cf = unsafe { TISGetInputSourceProperty(src, kTISPropertyInputSourceID) };
    if cf.is_null() {
        return None;
    }
    Some(unsafe { CFString::wrap_under_get_rule(cf as CFStringRef) }.to_string())
}

pub(super) unsafe fn source_id_to_layout_id(src: TISInputSourceRef) -> Option<LayoutId> {
    let s = unsafe { source_id_string(src) }?;
    Some(LayoutId::new(tis_id_to_bcp47(&s).unwrap_or(s)))
}

/// `"com.apple.keylayout.US"` → `"en-US"`. Tiny built-in table for the
/// layouts most likely to be enabled. Anything unmapped falls through
/// as the raw TIS ID, which is still a stable opaque LayoutId.
pub(super) fn tis_id_to_bcp47(id: &str) -> Option<String> {
    Some(
        match id {
            "com.apple.keylayout.US" => "en-US",
            "com.apple.keylayout.ABC" => "en-US",
            "com.apple.keylayout.USInternational-PC" => "en-US",
            "com.apple.keylayout.British" => "en-GB",
            "com.apple.keylayout.Ukrainian" => "uk-UA",
            "com.apple.keylayout.Ukrainian-PC" => "uk-UA",
            "com.apple.keylayout.UkrainianWin" => "uk-UA",
            "com.apple.keylayout.Russian" => "ru-RU",
            "com.apple.keylayout.Russian-Phonetic" => "ru-RU",
            "com.apple.keylayout.RussianWin" => "ru-RU",
            "com.apple.keylayout.German" => "de-DE",
            "com.apple.keylayout.French" => "fr-FR",
            "com.apple.keylayout.Spanish" => "es-ES",
            "com.apple.keylayout.Polish" => "pl-PL",
            "com.apple.keylayout.PolishPro" => "pl-PL",
            "com.apple.keylayout.Greek" => "el-GR",
            "com.apple.keylayout.GreekPolytonic" => "el-GR",
            "com.apple.keylayout.Czech" => "cs-CZ",
            "com.apple.keylayout.Czech-QWERTY" => "cs-CZ",
            "com.apple.keylayout.Hebrew" => "he-IL",
            "com.apple.keylayout.Hebrew-PC" => "he-IL",
            "com.apple.keylayout.Hebrew-QWERTY" => "he-IL",
            "com.apple.keylayout.Arabic" => "ar",
            "com.apple.keylayout.ArabicPC" => "ar",
            "com.apple.keylayout.Arabic-QWERTY" => "ar",
            "com.apple.keylayout.Arabic-AZERTY" => "ar",
            "com.apple.keylayout.Arabic-NorthAfrica" => "ar",
            "com.apple.keylayout.Turkish" => "tr-TR",
            "com.apple.keylayout.Turkish-Standard" => "tr-TR",
            "com.apple.keylayout.Turkish-QWERTY-PC" => "tr-TR",
            "com.apple.keylayout.Bulgarian" => "bg-BG",
            "com.apple.keylayout.Bulgarian-Phonetic" => "bg-BG",
            "com.apple.keylayout.Italian" => "it-IT",
            "com.apple.keylayout.Italian-Pro" => "it-IT",
            "com.apple.keylayout.Portuguese" => "pt-PT",
            "com.apple.keylayout.Brazilian" => "pt-BR",
            "com.apple.keylayout.Dutch" => "nl-NL",
            "com.apple.keylayout.Swedish" => "sv-SE",
            "com.apple.keylayout.SwedishPro" => "sv-SE",
            "com.apple.keylayout.Danish" => "da-DK",
            "com.apple.keylayout.Norwegian" => "nb-NO",
            "com.apple.keylayout.NorwegianExtended" => "nb-NO",
            "com.apple.keylayout.Finnish" => "fi-FI",
            "com.apple.keylayout.FinnishExtended" => "fi-FI",
            "com.apple.keylayout.Icelandic" => "is-IS",
            "com.apple.keylayout.Romanian" => "ro-RO",
            "com.apple.keylayout.Romanian-Standard" => "ro-RO",
            "com.apple.keylayout.Hungarian" => "hu-HU",
            "com.apple.keylayout.Slovak" => "sk-SK",
            "com.apple.keylayout.Slovak-QWERTY" => "sk-SK",
            "com.apple.keylayout.Slovenian" => "sl-SI",
            "com.apple.keylayout.Croatian" => "hr-HR",
            "com.apple.keylayout.Croatian-PC" => "hr-HR",
            "com.apple.keylayout.Serbian" => "sr-RS",
            "com.apple.keylayout.Lithuanian" => "lt-LT",
            "com.apple.keylayout.Latvian" => "lv-LV",
            "com.apple.keylayout.Estonian" => "et-EE",
            "com.apple.keylayout.Albanian" => "sq-AL",
            "com.apple.keylayout.Macedonian" => "mk-MK",
            "com.apple.keylayout.Byelorussian" => "be-BY",
            "com.apple.keylayout.Irish" => "ga-IE",
            "com.apple.keylayout.IrishExtended" => "ga-IE",
            "com.apple.keylayout.Welsh" => "cy-GB",
            "com.apple.keylayout.Maltese" => "mt-MT",
            "com.apple.keylayout.Georgian-QWERTY" => "ka-GE",
            "com.apple.keylayout.Azeri" => "az-AZ",
            "com.apple.keylayout.Kazakh" => "kk-KZ",
            "com.apple.keylayout.Mongolian-Cyrillic" => "mn-MN",
            "com.apple.keylayout.SwissGerman" => "de-CH",
            "com.apple.keylayout.SwissFrench" => "fr-CH",
            "com.apple.keylayout.Belgian" => "fr-BE",
            "com.apple.keylayout.Canadian" => "fr-CA",
            "com.apple.keylayout.Canadian-CSA" => "fr-CA",
            "com.apple.keylayout.CanadianFrench-PC" => "fr-CA",
            "com.apple.keylayout.LatinAmerican" => "es-MX",
            "com.apple.keylayout.Persian" => "fa-IR",
            "com.apple.keylayout.Persian-QWERTY" => "fa-IR",
            "com.apple.keylayout.Thai" => "th-TH",
            "com.apple.keylayout.Vietnamese" => "vi-VN",
            "com.apple.keylayout.Hindi" => "hi-IN",
            "com.apple.keylayout.Devanagari-QWERTY" => "hi-IN",
            _ => return None,
        }
        .to_owned(),
    )
}

/// Inverse of [`tis_id_to_bcp47`], so `switch_to(LayoutId("uk-UA"))`
/// finds the right TIS source. Falls back to the input string.
///
/// Deliberately narrower than the forward table: this names the source
/// we *ask macOS to select*, so only the base id each language is
/// certain to have gets an entry. A wrong guess forward costs nothing —
/// the id stays a stable opaque `LayoutId` — whereas a wrong guess here
/// silently targets a source the user does not have.
pub(super) fn bcp47_to_tis_id(id: &str) -> Option<String> {
    Some(
        match id {
            "en-US" => "com.apple.keylayout.US",
            "en-GB" => "com.apple.keylayout.British",
            "uk-UA" => "com.apple.keylayout.Ukrainian-PC",
            "ru-RU" => "com.apple.keylayout.Russian",
            "de-DE" => "com.apple.keylayout.German",
            "fr-FR" => "com.apple.keylayout.French",
            "es-ES" => "com.apple.keylayout.Spanish",
            "pl-PL" => "com.apple.keylayout.Polish",
            "el-GR" => "com.apple.keylayout.Greek",
            "cs-CZ" => "com.apple.keylayout.Czech",
            "he-IL" => "com.apple.keylayout.Hebrew",
            "ar" => "com.apple.keylayout.Arabic",
            "tr-TR" => "com.apple.keylayout.Turkish",
            "bg-BG" => "com.apple.keylayout.Bulgarian",
            "it-IT" => "com.apple.keylayout.Italian",
            "pt-PT" => "com.apple.keylayout.Portuguese",
            "pt-BR" => "com.apple.keylayout.Brazilian",
            "nl-NL" => "com.apple.keylayout.Dutch",
            "sv-SE" => "com.apple.keylayout.Swedish",
            "da-DK" => "com.apple.keylayout.Danish",
            "nb-NO" => "com.apple.keylayout.Norwegian",
            "fi-FI" => "com.apple.keylayout.Finnish",
            "is-IS" => "com.apple.keylayout.Icelandic",
            "ro-RO" => "com.apple.keylayout.Romanian",
            "hu-HU" => "com.apple.keylayout.Hungarian",
            "sk-SK" => "com.apple.keylayout.Slovak",
            "sl-SI" => "com.apple.keylayout.Slovenian",
            "hr-HR" => "com.apple.keylayout.Croatian",
            "sr-RS" => "com.apple.keylayout.Serbian",
            "lt-LT" => "com.apple.keylayout.Lithuanian",
            "lv-LV" => "com.apple.keylayout.Latvian",
            "et-EE" => "com.apple.keylayout.Estonian",
            "sq-AL" => "com.apple.keylayout.Albanian",
            "mk-MK" => "com.apple.keylayout.Macedonian",
            "be-BY" => "com.apple.keylayout.Byelorussian",
            "ga-IE" => "com.apple.keylayout.Irish",
            "cy-GB" => "com.apple.keylayout.Welsh",
            "mt-MT" => "com.apple.keylayout.Maltese",
            "az-AZ" => "com.apple.keylayout.Azeri",
            "kk-KZ" => "com.apple.keylayout.Kazakh",
            "de-CH" => "com.apple.keylayout.SwissGerman",
            "fr-CH" => "com.apple.keylayout.SwissFrench",
            "fr-BE" => "com.apple.keylayout.Belgian",
            "fr-CA" => "com.apple.keylayout.Canadian",
            "es-MX" => "com.apple.keylayout.LatinAmerican",
            "fa-IR" => "com.apple.keylayout.Persian",
            "th-TH" => "com.apple.keylayout.Thai",
            "vi-VN" => "com.apple.keylayout.Vietnamese",
            _ => return None,
        }
        .to_owned(),
    )
}
