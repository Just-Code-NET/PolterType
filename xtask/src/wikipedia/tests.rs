use super::*;

#[test]
fn markup_goes_and_prose_stays() {
    let text = "{{Infobox|name=Foo bar}}'''Ħobż''' u [[ħalib|ħalib tajjeb]] <ref>Source in English</ref> http://x.org/a b {{nested {{inner}} more}}fine.";
    let stripped = strip_markup(text);
    let mut counts = HashMap::new();
    count_article(&stripped, &mut counts, false);
    for kept in ["ħobż", "ħalib", "tajjeb", "fine"] {
        assert!(counts.contains_key(kept), "{kept} in {counts:?}");
    }
    for gone in [
        "infobox", "foo", "source", "english", "inner", "more", "org",
    ] {
        assert!(!counts.contains_key(gone), "{gone} in {counts:?}");
    }
}

#[test]
fn ethiopic_only_keeps_only_that_script() {
    let mut counts = HashMap::new();
    count_article("ሰላም ሰላም hello ዓለም", &mut counts, true);
    assert_eq!(counts.get("ሰላም"), Some(&2));
    assert!(counts.contains_key("ዓለም"));
    assert!(!counts.contains_key("hello"));
}

#[test]
fn only_words_seen_often_enough_qualify() {
    let words = count_words(&include_bytes!("fixture.xml.bz2")[..], 2, false).unwrap();
    assert!(words.contains("kelma"), "{words:?}");
    assert!(words.contains("ħobż"), "{words:?}");
    assert!(!words.contains("rari"), "seen once: {words:?}");
    assert!(
        !words.contains("mediawiki") && !words.contains("page"),
        "outside <text>: {words:?}"
    );
}
