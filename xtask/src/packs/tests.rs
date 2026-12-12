use super::*;

#[test]
fn a_file_name_resolves_to_its_dictionary_stem() {
    assert_eq!(stem_of("nl_nl.fst"), Some("nl_nl"));
    assert_eq!(stem_of("nl_nl-surface.fst"), Some("nl_nl"));
    assert_eq!(stem_of("nl_nl-stop.txt"), Some("nl_nl"));
    assert_eq!(stem_of("nl_nl-weak.txt"), Some("nl_nl"));
    assert_eq!(stem_of("README.md"), None);
}
