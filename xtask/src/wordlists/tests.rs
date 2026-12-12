use super::*;

/// The regression that made this module worth testing: `pl_PL` and
/// `el_GR` declare non-Latin-1 codepages, and decoding their `.dic`
/// as Latin-1 produced plausible-looking mojibake — `słowo` came out
/// as `s³owo`, so it neither matched a lookup nor tripped any check.
#[test]
fn latin2_high_bytes_decode_to_polish_letters() {
    // 0xB3 0xF1 0xBF 0xB9 is `łńżš` in ISO-8859-2 and `³ñ¿¹` in
    // Latin-1.
    let decoded = decode_high(&[0xB3, 0xF1, 0xBF, 0xB9], &LATIN2_HIGH);
    assert_eq!(decoded, "łńżš");
}

#[test]
fn greek_high_bytes_decode_to_greek_letters() {
    // `αλφά` — the same bytes read as Latin-1 give `áëöÜ`.
    let decoded = decode_high(&[0xE1, 0xEB, 0xF6, 0xDC], &GREEK_HIGH);
    assert_eq!(decoded, "αλφά");
}

#[test]
fn codepages_agree_with_ascii_below_a0() {
    for table in [&LATIN2_HIGH, &GREEK_HIGH] {
        let ascii: Vec<u8> = (0x20u8..0x7F).collect();
        let decoded = decode_high(&ascii, table);
        assert!(
            decoded.chars().eq(ascii.iter().map(|&b| b as char)),
            "bytes below 0xA0 must pass through unchanged"
        );
    }
}

#[test]
fn set_directive_selects_the_codepage() {
    let cases = [
        ("SET UTF-8\n", Encoding::Utf8),
        ("SET ISO8859-1\n", Encoding::Latin1),
        ("SET ISO-8859-1\n", Encoding::Latin1),
        ("SET WINDOWS-1252\n", Encoding::Latin1),
        ("SET ISO8859-2\n", Encoding::Latin2),
        ("SET ISO8859-7\n", Encoding::Greek),
        // Real files lead with comments — el_GR does exactly this.
        (
            "# greek affix file\n#\nSET ISO8859-7\nTRY abc\n",
            Encoding::Greek,
        ),
    ];
    for (text, want) in cases {
        let got = encoding_of_aff(text.as_bytes()).expect("declared encoding should be recognised");
        assert_eq!(got, want, "for `{}`", text.escape_debug());
    }
}

/// pt_BR's `.aff` opens with a UTF-8 BOM. Left on, it glues itself to
/// the `SET` keyword on line 1 and the directive reads as absent.
#[test]
fn leading_bom_does_not_hide_the_set_line() {
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(b"SET UTF-8\nFLAG UTF-8\n");
    assert_eq!(
        encoding_of_aff(&bytes).expect("BOM must be skipped"),
        Encoding::Utf8
    );
}

/// ar's `.aff` writes `SET\tUTF-8` on line 360, after a 333-entry `AF`
/// table — past any head-of-file preview and not matched by `"SET "`.
#[test]
fn tab_separated_set_deep_in_the_file_is_found() {
    let mut text = String::from("FLAG\tlong\n");
    for i in 0..400 {
        text.push_str(&format!(
            "AF TaTbTcTdTeTfThTiTjTkTlTmTnToTpTqTrTsTtTuTvTxTy # {i}\n"
        ));
    }
    text.push_str("SET\tUTF-8\nTRY\tabc\n");
    assert_eq!(
        encoding_of_aff(text.as_bytes()).expect("late, tab-separated SET must be found"),
        Encoding::Utf8
    );
}

/// Both of these used to silently mean "decode as Latin-1", which is
/// the behaviour that shipped broken dictionaries. They must fail.
#[test]
fn unknown_and_missing_encodings_are_errors() {
    let err = encoding_of_aff(b"SET KOI8-R\n").expect_err("unknown codepage must fail");
    assert!(err.to_string().contains("KOI8-R"), "names it: {err}");

    let err = encoding_of_aff(b"TRY abc\nSFX A Y 0\n").expect_err("missing SET must fail");
    assert!(err.to_string().contains("SET"), "explains itself: {err}");
}

#[test]
fn extras_prefix_then_respell_then_drop() {
    let mut words: BTreeSet<String> = ["سلام", "كتاب", "حصي"].map(String::from).into();
    let extras = Extras {
        prefixes: &["ال"],
        respell: &[("لا", "ﻻ")],
        drop: &["حصي"],
    };
    apply_extras(&mut words, &extras);
    for want in ["سلام", "السلام", "سﻻم", "السﻻم", "الكتاب", "الحصي"]
    {
        assert!(words.contains(want), "missing `{want}`");
    }
    assert!(!words.contains("حصي"), "a dropped form must stay dropped");
}

/// A source whose output stem names no catalog language builds a
/// dictionary nothing loads. The reverse — a language with no source —
/// is legal (layout only), so only this direction is checked.
#[test]
fn every_hunspell_output_belongs_to_a_catalog_language() {
    let catalog = include_str!("../../../data/languages.toml");
    for source in crate::consts::HUNSPELL_SOURCES {
        let stem = source.output.trim_end_matches(".txt.gz");
        assert!(
            catalog.contains(&format!("stem = \"{stem}\"")),
            "{} writes {}, but data/languages.toml has no `{stem}` language",
            source.base,
            source.output
        );
    }
}

#[test]
fn latin9_reads_the_eight_letters_that_differ_from_latin1() {
    let dir = std::env::temp_dir().join(format!("pt-latin9-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("x.dic");
    // šžõä in ISO-8859-15: a8 b8 f5 e4 — `¨¸õä` if read as Latin-1.
    std::fs::write(&path, [0xA8, 0xB8, 0xF5, 0xE4]).unwrap();
    assert_eq!(read_hunspell_text(&path, Encoding::Latin9).unwrap(), "šžõä");
    assert_eq!(
        encoding_of_aff(b"SET ISO8859-15\n").unwrap(),
        Encoding::Latin9
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_frequency_list_keeps_frequent_words_made_of_letters() {
    let list = "ja 2030141\nSe 1832599\nhän 1742472\nxyzzy 2\n123 900\n-viiva 50\nvuo'si 40\nkoti-ovi 30\nilman- 20\nbad_word 99\n";
    let words = parse_frequency(list, 5);
    assert!(words.contains("ja") && words.contains("se"), "{words:?}");
    assert!(words.contains("hän"));
    assert!(words.contains("vuo'si") && words.contains("koti-ovi"));
    for rejected in ["xyzzy", "123", "-viiva", "ilman-", "bad_word"] {
        assert!(!words.contains(rejected), "{rejected} should be dropped");
    }
}

#[test]
fn a_dic_line_loses_its_morphological_fields_and_keeps_its_flags() {
    assert_eq!(dic_entry("og\t700"), ("og", ""));
    assert_eq!(dic_entry("észrevétel/4\t3"), ("észrevétel", "4"));
    assert_eq!(dic_entry("kat/S po:noun"), ("kat", "S"));
    assert_eq!(dic_entry("plain"), ("plain", ""));
    // A space that is part of the entry stays.
    assert_eq!(dic_entry("a priori/X"), ("a priori", "X"));
}

#[test]
fn abbreviations_are_not_words_but_caseless_scripts_are_untouched() {
    for abbreviation in ["SZS", "SMS", "ČSAV"] {
        assert!(is_abbreviation(abbreviation), "{abbreviation}");
    }
    for word in ["Praha", "e", "I", "كتاب", "ספר", "สวัสดี", "CD-ROM2x"] {
        assert!(!is_abbreviation(word), "{word}");
    }
}

#[test]
fn invalid_utf8_bytes_stay_distinct_instead_of_collapsing() {
    let text = decode_utf8_keeping_bytes(b"ab\xFFc\xFEd\xC3\xA9");
    assert_eq!(text.chars().count(), 7);
    let flags: Vec<char> = text.chars().filter(|c| *c >= '\u{F700}').collect();
    assert_eq!(flags.len(), 2);
    assert_ne!(
        flags[0], flags[1],
        "two different bytes must stay two different flags"
    );
    assert!(text.ends_with('é'));
}
