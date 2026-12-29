use gateway_ocr::{Languages, MOST_LANGUAGES, ReadingError};

fn tags(tags: &[&str]) -> Result<Languages, ReadingError> {
    Languages::new(tags.iter().map(|tag| (*tag).to_owned()).collect())
}

#[test]
fn english_is_the_default() {
    assert_eq!(Languages::default().tags(), ["en-US"]);
}

#[test]
fn the_tags_of_the_caller_are_kept_in_their_order() {
    let chosen = tags(&["de-DE", "zh-Hans"]);
    let kept = chosen.map(|chosen| chosen.tags().to_vec());
    assert_eq!(kept, Ok(vec!["de-DE".to_owned(), "zh-Hans".to_owned()]));
}

#[test]
fn a_list_that_is_empty_long_or_odd_is_refused() {
    let many = ["en"; MOST_LANGUAGES + 1];
    let long = "a".repeat(36);
    let lists: [&[&str]; 6] = [&[], &many, &[""], &["en US"], &["en\n"], &[long.as_str()]];
    for list in lists {
        assert_eq!(tags(list), Err(ReadingError::Languages), "{list:?}");
    }
}
