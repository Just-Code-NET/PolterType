use super::*;

fn shipped() -> Vec<Language> {
    parse_catalog(include_str!("../../../../data/languages.toml"))
}

#[test]
fn the_shipped_catalog_parses_with_every_language() {
    let langs = shipped();
    assert!(langs.len() > 50, "only {} languages parsed", langs.len());
    let fr_ca = langs.iter().find(|l| l.id == "fr-CA").unwrap();
    assert_eq!(
        fr_ca.dictionary, "fr_fr",
        "a regional keyboard borrows its language's words"
    );
    assert!(langs.iter().find(|l| l.id == "nl-NL").unwrap().downloadable);
    assert!(
        langs.iter().find(|l| l.id == "nl-BE").unwrap().downloadable,
        "a regional keyboard is downloadable when the dictionary it borrows is"
    );
    assert!(langs.iter().find(|l| l.id == "fr-CA").unwrap().downloadable);
    assert!(langs.iter().find(|l| l.id == "uk-UA").unwrap().downloadable);
    assert!(
        !langs.iter().find(|l| l.id == "en-US").unwrap().downloadable,
        "English ships in the installers"
    );
}

#[test]
fn a_broken_catalog_is_an_empty_list_not_a_failure() {
    assert!(parse_catalog("languages = 5").is_empty());
    assert!(parse_catalog("").is_empty());
}

#[test]
fn dictionary_state_follows_the_files_on_disk() {
    let tmp = std::env::temp_dir().join(format!("pt-packs-{}", std::process::id()));
    let data = tmp.join("data");
    let pack = tmp.join("pack");
    std::fs::create_dir_all(data.join("wordlists")).unwrap();
    std::fs::create_dir_all(pack.join("wordlists")).unwrap();
    std::fs::write(data.join("wordlists/en_us.fst"), b"x").unwrap();
    std::fs::write(pack.join("wordlists/nl_nl.fst"), b"x").unwrap();
    let langs = shipped();
    let by = |id: &str| langs.iter().find(|l| l.id == id).unwrap().clone();
    let roots = vec![pack];
    assert_eq!(
        dictionary_state(&by("en-US"), &data, &roots),
        DictionaryState::Bundled
    );
    assert_eq!(
        dictionary_state(&by("nl-NL"), &data, &roots),
        DictionaryState::Installed
    );
    assert_eq!(
        dictionary_state(&by("nl-BE"), &data, &roots),
        DictionaryState::Installed
    );
    assert_eq!(
        dictionary_state(&by("sv-SE"), &data, &roots),
        DictionaryState::Available
    );
    // Every catalog language has a source today; a language that has none is
    // what `LayoutOnly` is for, so it is built by hand.
    let none = Language {
        downloadable: false,
        ..by("sv-SE")
    };
    assert_eq!(
        dictionary_state(&none, &data, &roots),
        DictionaryState::LayoutOnly
    );
    std::fs::remove_dir_all(&tmp).unwrap();
}
