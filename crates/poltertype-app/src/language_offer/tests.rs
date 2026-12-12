#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;

/// A catalog and a data directory holding only English, as an installer
/// leaves them.
fn data_dir(test: &str) -> std::path::PathBuf {
    // One directory per test: they run in parallel and each removes its own.
    let dir = std::env::temp_dir().join(format!("pt-offer-{}-{test}", std::process::id()));
    std::fs::create_dir_all(dir.join("wordlists")).unwrap();
    std::fs::write(
        dir.join("languages.toml"),
        include_str!("../../../../data/languages.toml"),
    )
    .unwrap();
    std::fs::write(dir.join("wordlists/en_us.fst"), b"x").unwrap();
    dir
}

fn ids(list: &[&str]) -> Vec<LayoutId> {
    list.iter().map(|s| LayoutId::from(*s)).collect()
}

#[test]
fn every_keyboard_without_its_dictionary_is_listed() {
    let dir = data_dir("once");
    let active = ids(&["en-US", "uk-UA", "nl-BE", "nl-NL", "fi-FI"]);
    assert_eq!(
        missing(&active, &dir, None),
        vec!["fi_fi", "nl_nl", "uk_ua"],
        "English is bundled; Belgian and Dutch share one pack"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_language_with_no_dictionary_anywhere_is_never_listed() {
    let dir = data_dir("never");
    // No catalog language lacks a source today; one that does is a row
    // without `download`.
    std::fs::write(
        dir.join("languages.toml"),
        "languages = [{ stem = \"xx_xx\", id = \"xx-XX\", name = \"X\", english = \"X\", region = \"europe\" }]",
    )
    .unwrap();
    assert!(missing(&ids(&["xx-XX"]), &dir, None).is_empty());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_removed_dictionary_is_not_fetched_again() {
    let dir = data_dir("removed");
    let packs = dir.join("packs");
    poltertype_update::remove_pack("uk_ua", &packs).unwrap();
    assert_eq!(
        missing(&ids(&["uk-UA", "pl-PL"]), &dir, Some(&packs)),
        vec!["pl_pl"]
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
