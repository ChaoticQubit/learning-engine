use host::Version;

#[test]
fn versions_are_ordered_by_their_numbers() {
    assert!(Version::parse("10.0.0") > Version::parse("9.9.9"));
    assert!(Version::parse("1.2.3") < Version::parse("1.2.10"));
}

#[test]
fn anything_but_three_numbers_is_no_version() {
    for text in [
        "", "1", "1.2", "1.2.3.4", "1.2.x", "+1.2.3", " 1.2.3", "1.2.-3",
    ] {
        assert_eq!(Version::parse(text), None, "{text:?}");
    }
    assert!(Version::parse("0.0.0").is_some());
}
