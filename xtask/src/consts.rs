//! Upstream dictionary source URLs.

use crate::enums::ExpandMode;
use crate::types::{Extras, FrequencySource, HunspellSource, WikiSource};

pub(crate) const EN_URL: &str =
    "https://raw.githubusercontent.com/dwyl/english-words/master/words_alpha.txt";

pub(crate) const UK_README_URL: &str =
    "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/uk_UA/README_uk_UA.txt";

/// The [`Extras`] of a dictionary that needs none.
pub(crate) const NO_EXTRAS: Extras = Extras {
    prefixes: &[],
    respell: &[],
    drop: &[],
};

/// The Hunspell-derived bundled languages, one [`HunspellSource`] each.
///
/// Without affix expansion ~70 % of common verb and declension forms
/// are missing — see DECISIONS.md (2026-05-07).
///
/// Keep in lock-step with `poltertype-core/build.rs::LAYOUTS`: a
/// language with a layout but no entry here gets an empty FST and
/// plausibility-only detection, which is legal but rarely intended.
pub(crate) const HUNSPELL_SOURCES: &[HunspellSource] = &[
    HunspellSource {
        base: "uk_UA",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/uk_UA/uk_UA.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/uk_UA/uk_UA.aff",
        output: "uk_ua.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "ru_RU",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/ru_RU/ru_RU.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/ru_RU/ru_RU.aff",
        output: "ru_ru.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "de_DE_frami",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/de/de_DE_frami.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/de/de_DE_frami.aff",
        output: "de_de.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "es_ES",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/es/es_ES.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/es/es_ES.aff",
        output: "es_es.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    // French moved down a level upstream (`fr_FR/` → `fr_FR/
    // dictionaries/`) and the old URLs 404'd for months, because the
    // fetch reported on stderr and still exited 0. The failure tally in
    // `fetch_wordlists` exists so the next one of these cannot pass for
    // a green run.
    HunspellSource {
        base: "fr",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/fr_FR/dictionaries/fr.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/fr_FR/dictionaries/fr.aff",
        output: "fr_fr.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "pl_PL",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/pl_PL/pl_PL.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/pl_PL/pl_PL.aff",
        output: "pl_pl.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "cs_CZ",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/cs_CZ/cs_CZ.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/cs_CZ/cs_CZ.aff",
        output: "cs_cz.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "el_GR",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/el_GR/el_GR.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/el_GR/el_GR.aff",
        output: "el_gr.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "he_IL",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/he_IL/he_IL.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/he_IL/he_IL.aff",
        output: "he_il.txt.gz",
        expand: ExpandMode::StemsOnly,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "ar",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/ar/ar.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/ar/ar.aff",
        output: "ar.txt.gz",
        expand: ExpandMode::StemsOnly,
        extras: Extras {
            // The definite article and the clitics that fuse with it.
            // Stems carry none of them, and `ال` starts a large share
            // of running Arabic text. Safe against English: every one
            // ends in `hg` / `gg` on the en-US keys, which no English
            // word starts with.
            prefixes: &["ال", "وال", "بال", "فال", "كال", "لل"],
            // The lam-alef keys type one presentation-form code point
            // (see `ar.toml`), so `hgsbl` renders as `السﻻم`.
            respell: &[("لا", "ﻻ"), ("لأ", "ﻷ"), ("لإ", "ﻹ"), ("لآ", "ﻵ")],
            // `حصي` is what `pwd` types as on Arabic 101, and the
            // standard spelling of "pebbles" is `حصى` — kept out so the
            // shell entry in `en_us-extras.txt` does not veto it.
            drop: &["حصي"],
        },
    },
    HunspellSource {
        base: "tr_TR",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/tr_TR/tr_TR.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/tr_TR/tr_TR.aff",
        output: "tr_tr.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "bg_BG",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/bg_BG/bg_BG.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/bg_BG/bg_BG.aff",
        output: "bg_bg.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "it_IT",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/it_IT/it_IT.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/it_IT/it_IT.aff",
        output: "it_it.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "pt_PT",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/pt_PT/pt_PT.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/pt_PT/pt_PT.aff",
        output: "pt_pt.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "pt_BR",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/pt_BR/pt_BR.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/pt_BR/pt_BR.aff",
        output: "pt_br.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    // The language packs (`download = true` in the catalog). Most come from
    // LibreOffice; Welsh, Basque, Irish, Armenian, Georgian and Macedonian
    // from wooorm/dictionaries, which republishes each upstream under its
    // own licence. Finnish, Maltese, Kazakh, Azerbaijani, Amharic and Zulu
    // have no Hunspell source in either, and ship a layout only.
    HunspellSource {
        base: "nl_NL",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/nl_NL/nl_NL.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/nl_NL/nl_NL.aff",
        output: "nl_nl.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "sv_SE",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/sv_SE/dictionaries/sv_SE.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/sv_SE/dictionaries/sv_SE.aff",
        output: "sv_se.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "da_DK",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/da_DK/da_DK.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/da_DK/da_DK.aff",
        output: "da_dk.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "nb_NO",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/no/nb_NO.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/no/nb_NO.aff",
        output: "nb_no.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "ro_RO",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/ro/ro_RO.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/ro/ro_RO.aff",
        output: "ro_ro.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "sk_SK",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/sk_SK/sk_SK.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/sk_SK/sk_SK.aff",
        output: "sk_sk.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "sl_SI",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/sl_SI/sl_SI.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/sl_SI/sl_SI.aff",
        output: "sl_si.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "hr_HR",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/hr_HR/hr_HR.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/hr_HR/hr_HR.aff",
        output: "hr_hr.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "sr",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/sr/sr.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/sr/sr.aff",
        output: "sr_rs.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "lt_LT",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/lt_LT/lt.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/lt_LT/lt.aff",
        output: "lt_lt.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "lv_LV",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/lv_LV/lv_LV.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/lv_LV/lv_LV.aff",
        output: "lv_lv.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "et_EE",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/et_EE/et_EE.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/et_EE/et_EE.aff",
        output: "et_ee.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    // `StemsOnly`: Full expansion is 30 million forms from 232k stems — a
    // pack of hundreds of MB, and a build script that holds them all in
    // memory twice. The stems keep Galician recognisable at a fraction.
    HunspellSource {
        base: "gl_ES",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/gl/gl_ES.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/gl/gl_ES.aff",
        output: "gl_es.txt.gz",
        expand: ExpandMode::StemsOnly,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "is",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/is/is.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/is/is.aff",
        output: "is_is.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "sq_AL",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/sq_AL/sq_AL.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/sq_AL/sq_AL.aff",
        output: "sq_al.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "bs_BA",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/bs_BA/bs_BA.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/bs_BA/bs_BA.aff",
        output: "bs_ba.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "af_ZA",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/af_ZA/af_ZA.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/af_ZA/af_ZA.aff",
        output: "af_za.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "vi_VN",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/vi/vi_VN.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/vi/vi_VN.aff",
        output: "vi_vn.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "ca",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/ca/dictionaries/ca.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/ca/dictionaries/ca.aff",
        output: "ca_es.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "be-official",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/be_BY/be-official.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/be_BY/be-official.aff",
        output: "be_by.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "fa-IR",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/fa_IR/fa-IR.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/fa_IR/fa-IR.aff",
        output: "fa_ir.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    // `StemsOnly`, plus the frequency supplement below: with its `AF` table
    // read, `Full` chains case endings after possessives after plurals
    // without end (stopped at 14 GB), and even one layer of affixes is tens
    // of millions of forms — a pack of tens of megabytes for one language.
    HunspellSource {
        base: "hu_HU",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/hu_HU/hu_HU.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/hu_HU/hu_HU.aff",
        output: "hu_hu.txt.gz",
        expand: ExpandMode::StemsOnly,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "hi_IN",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/hi_IN/hi_IN.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/hi_IN/hi_IN.aff",
        output: "hi_in.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "id_ID",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/id/id_ID.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/id/id_ID.aff",
        output: "id_id.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    // `StemsOnly`: the Mongolian affix table does not terminate in any
    // useful time under `Full` — the run was killed after ten minutes.
    HunspellSource {
        base: "mn_MN",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/mn_MN/mn_MN.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/mn_MN/mn_MN.aff",
        output: "mn_mn.txt.gz",
        expand: ExpandMode::StemsOnly,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "sw_TZ",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/sw_TZ/sw_TZ.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/sw_TZ/sw_TZ.aff",
        output: "sw_ke.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "th_TH",
        dic: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/th_TH/th_TH.dic",
        aff: "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/th_TH/th_TH.aff",
        output: "th_th.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "wooorm-cy",
        dic: "https://raw.githubusercontent.com/wooorm/dictionaries/main/dictionaries/cy/index.dic",
        aff: "https://raw.githubusercontent.com/wooorm/dictionaries/main/dictionaries/cy/index.aff",
        output: "cy_gb.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    // `StemsOnly`: Basque affixes chain without bound; `Full` passed 16 GB of
    // RAM and was stopped.
    HunspellSource {
        base: "wooorm-eu",
        dic: "https://raw.githubusercontent.com/wooorm/dictionaries/main/dictionaries/eu/index.dic",
        aff: "https://raw.githubusercontent.com/wooorm/dictionaries/main/dictionaries/eu/index.aff",
        output: "eu_es.txt.gz",
        expand: ExpandMode::StemsOnly,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "wooorm-ga",
        dic: "https://raw.githubusercontent.com/wooorm/dictionaries/main/dictionaries/ga/index.dic",
        aff: "https://raw.githubusercontent.com/wooorm/dictionaries/main/dictionaries/ga/index.aff",
        output: "ga_ie.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "wooorm-hy",
        dic: "https://raw.githubusercontent.com/wooorm/dictionaries/main/dictionaries/hy/index.dic",
        aff: "https://raw.githubusercontent.com/wooorm/dictionaries/main/dictionaries/hy/index.aff",
        output: "hy_am.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "wooorm-ka",
        dic: "https://raw.githubusercontent.com/wooorm/dictionaries/main/dictionaries/ka/index.dic",
        aff: "https://raw.githubusercontent.com/wooorm/dictionaries/main/dictionaries/ka/index.aff",
        output: "ka_ge.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    HunspellSource {
        base: "wooorm-mk",
        dic: "https://raw.githubusercontent.com/wooorm/dictionaries/main/dictionaries/mk/index.dic",
        aff: "https://raw.githubusercontent.com/wooorm/dictionaries/main/dictionaries/mk/index.aff",
        output: "mk_mk.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
    // Azerbaijani: mozillaz/spellchecker (MPL-2.0), wordlist from
    // azerdict.com. LibreOffice has no Azerbaijani dictionary.
    HunspellSource {
        base: "mozillaz-az",
        dic: "https://raw.githubusercontent.com/mozillaz/spellchecker/master/dictionaries/az.dic",
        aff: "https://raw.githubusercontent.com/mozillaz/spellchecker/master/dictionaries/az.aff",
        output: "az_az.txt.gz",
        expand: ExpandMode::Full,
        extras: NO_EXTRAS,
    },
];

/// ISO-8859-2 (Latin-2) high half, `0xA0..=0xFF` → Unicode. Generated
/// from Python's `iso-8859-2` codec rather than typed by hand.
/// `U+FFFD` marks a byte unassigned in the codepage.
pub(crate) const LATIN2_HIGH: [char; 96] = [
    '\u{00A0}', '\u{0104}', '\u{02D8}', '\u{0141}', '\u{00A4}', '\u{013D}', '\u{015A}', '\u{00A7}',
    '\u{00A8}', '\u{0160}', '\u{015E}', '\u{0164}', '\u{0179}', '\u{00AD}', '\u{017D}', '\u{017B}',
    '\u{00B0}', '\u{0105}', '\u{02DB}', '\u{0142}', '\u{00B4}', '\u{013E}', '\u{015B}', '\u{02C7}',
    '\u{00B8}', '\u{0161}', '\u{015F}', '\u{0165}', '\u{017A}', '\u{02DD}', '\u{017E}', '\u{017C}',
    '\u{0154}', '\u{00C1}', '\u{00C2}', '\u{0102}', '\u{00C4}', '\u{0139}', '\u{0106}', '\u{00C7}',
    '\u{010C}', '\u{00C9}', '\u{0118}', '\u{00CB}', '\u{011A}', '\u{00CD}', '\u{00CE}', '\u{010E}',
    '\u{0110}', '\u{0143}', '\u{0147}', '\u{00D3}', '\u{00D4}', '\u{0150}', '\u{00D6}', '\u{00D7}',
    '\u{0158}', '\u{016E}', '\u{00DA}', '\u{0170}', '\u{00DC}', '\u{00DD}', '\u{0162}', '\u{00DF}',
    '\u{0155}', '\u{00E1}', '\u{00E2}', '\u{0103}', '\u{00E4}', '\u{013A}', '\u{0107}', '\u{00E7}',
    '\u{010D}', '\u{00E9}', '\u{0119}', '\u{00EB}', '\u{011B}', '\u{00ED}', '\u{00EE}', '\u{010F}',
    '\u{0111}', '\u{0144}', '\u{0148}', '\u{00F3}', '\u{00F4}', '\u{0151}', '\u{00F6}', '\u{00F7}',
    '\u{0159}', '\u{016F}', '\u{00FA}', '\u{0171}', '\u{00FC}', '\u{00FD}', '\u{0163}', '\u{02D9}',
];

/// ISO-8859-7 (Greek) high half, `0xA0..=0xFF` → Unicode. Same
/// provenance and `U+FFFD` convention as [`LATIN2_HIGH`].
pub(crate) const GREEK_HIGH: [char; 96] = [
    '\u{00A0}', '\u{2018}', '\u{2019}', '\u{00A3}', '\u{20AC}', '\u{20AF}', '\u{00A6}', '\u{00A7}',
    '\u{00A8}', '\u{00A9}', '\u{037A}', '\u{00AB}', '\u{00AC}', '\u{00AD}', '\u{FFFD}', '\u{2015}',
    '\u{00B0}', '\u{00B1}', '\u{00B2}', '\u{00B3}', '\u{0384}', '\u{0385}', '\u{0386}', '\u{00B7}',
    '\u{0388}', '\u{0389}', '\u{038A}', '\u{00BB}', '\u{038C}', '\u{00BD}', '\u{038E}', '\u{038F}',
    '\u{0390}', '\u{0391}', '\u{0392}', '\u{0393}', '\u{0394}', '\u{0395}', '\u{0396}', '\u{0397}',
    '\u{0398}', '\u{0399}', '\u{039A}', '\u{039B}', '\u{039C}', '\u{039D}', '\u{039E}', '\u{039F}',
    '\u{03A0}', '\u{03A1}', '\u{FFFD}', '\u{03A3}', '\u{03A4}', '\u{03A5}', '\u{03A6}', '\u{03A7}',
    '\u{03A8}', '\u{03A9}', '\u{03AA}', '\u{03AB}', '\u{03AC}', '\u{03AD}', '\u{03AE}', '\u{03AF}',
    '\u{03B0}', '\u{03B1}', '\u{03B2}', '\u{03B3}', '\u{03B4}', '\u{03B5}', '\u{03B6}', '\u{03B7}',
    '\u{03B8}', '\u{03B9}', '\u{03BA}', '\u{03BB}', '\u{03BC}', '\u{03BD}', '\u{03BE}', '\u{03BF}',
    '\u{03C0}', '\u{03C1}', '\u{03C2}', '\u{03C3}', '\u{03C4}', '\u{03C5}', '\u{03C6}', '\u{03C7}',
    '\u{03C8}', '\u{03C9}', '\u{03CA}', '\u{03CB}', '\u{03CC}', '\u{03CD}', '\u{03CE}', '\u{FFFD}',
];

/// Languages with no Hunspell source anywhere we looked. OpenSubtitles
/// frequency lists (hermitdave/FrequencyWords, code MIT, data CC BY-SA 4.0)
/// give them a plain wordlist: no inflection, so a form the corpus never saw
/// is a miss, which is why the floor is low enough to keep rare real words.
pub(crate) const FREQUENCY_SOURCES: &[FrequencySource] = &[
    FrequencySource {
        output: "fi_fi.txt.gz",
        url: "https://raw.githubusercontent.com/hermitdave/FrequencyWords/master/content/2018/fi/fi_full.txt",
        min_count: 5,
        supplement: false,
    },
    FrequencySource {
        output: "kk_kz.txt.gz",
        url: "https://raw.githubusercontent.com/hermitdave/FrequencyWords/master/content/2018/kk/kk_full.txt",
        min_count: 1,
        supplement: false,
    },
];

/// Frequency lists that **add to** a dictionary Hunspell already produced:
/// Hunspell leaves out closed-class and modern words (hu `hogy`, nl `zijn`)
/// that a corpus has by the million. The floors are high on purpose — this
/// is for the words everyone writes, not for the tail where subtitle typos
/// live.
pub(crate) const SUPPLEMENT_SOURCES: &[FrequencySource] = &[
    FrequencySource {
        output: "hu_hu.txt.gz",
        url: "https://raw.githubusercontent.com/hermitdave/FrequencyWords/master/content/2018/hu/hu_full.txt",
        min_count: 5,
        supplement: true,
    },
    FrequencySource {
        output: "nl_nl.txt.gz",
        url: "https://raw.githubusercontent.com/hermitdave/FrequencyWords/master/content/2018/nl/nl_full.txt",
        min_count: 100,
        supplement: true,
    },
    FrequencySource {
        output: "et_ee.txt.gz",
        url: "https://raw.githubusercontent.com/hermitdave/FrequencyWords/master/content/2018/et/et_full.txt",
        min_count: 100,
        supplement: true,
    },
    FrequencySource {
        output: "gl_es.txt.gz",
        url: "https://raw.githubusercontent.com/hermitdave/FrequencyWords/master/content/2018/gl/gl_full.txt",
        min_count: 10,
        supplement: true,
    },
    FrequencySource {
        output: "eu_es.txt.gz",
        url: "https://raw.githubusercontent.com/hermitdave/FrequencyWords/master/content/2018/eu/eu_full.txt",
        min_count: 10,
        supplement: true,
    },
];

/// Languages with neither a dictionary nor a frequency list, counted out of
/// their own Wikipedia (CC BY-SA 4.0). Weak by construction — see
/// `wikipedia.rs` — and better than judging every word by its shape.
pub(crate) const WIKI_SOURCES: &[WikiSource] = &[
    WikiSource {
        output: "mt_mt.txt.gz",
        url: "https://dumps.wikimedia.org/mtwiki/latest/mtwiki-latest-pages-articles.xml.bz2",
        min_count: 3,
        ethiopic_only: false,
        supplement: false,
    },
    WikiSource {
        output: "am_et.txt.gz",
        url: "https://dumps.wikimedia.org/amwiki/latest/amwiki-latest-pages-articles.xml.bz2",
        min_count: 3,
        ethiopic_only: true,
        supplement: false,
    },
    WikiSource {
        output: "zu_za.txt.gz",
        url: "https://dumps.wikimedia.org/zuwiki/latest/zuwiki-latest-pages-articles.xml.bz2",
        min_count: 3,
        ethiopic_only: false,
        supplement: false,
    },
    WikiSource {
        output: "mn_mn.txt.gz",
        url: "https://dumps.wikimedia.org/mnwiki/latest/mnwiki-latest-pages-articles.xml.bz2",
        min_count: 8,
        ethiopic_only: false,
        supplement: true,
    },
];
