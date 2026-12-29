use gateway_ocr::{
    Corners, LONGEST_LINE, LONGEST_WORD, Line, MOST_WORDS, Reading, ReadingError, Span,
};

fn corners() -> Result<Corners, ReadingError> {
    Corners::fitted([[0.0, 0.0], [9.0, 0.0], [9.0, 9.0], [0.0, 9.0]], 10, 10)
}

fn word(text: &str) -> Result<Span, ReadingError> {
    Span::word(text.to_owned(), corners()?, 0.5)
}

fn line(text: &str, words: Vec<Span>) -> Result<Line, ReadingError> {
    let whole = Span::line(text.to_owned(), corners()?, 1.0)?;
    Ok(Line::new(whole, words))
}

#[test]
fn a_reading_holds_its_lines_and_words() -> Result<(), ReadingError> {
    let words = vec![word("two")?, word("words")?];
    let reading = Reading::new(vec![line("two words", words)?])?;
    let line = &reading.lines()[0];
    let whole = line.whole();
    assert_eq!((whole.text(), whole.confidence()), ("two words", 1.0));
    let words: Vec<_> = line.words().iter().map(Span::text).collect();
    assert_eq!(words, ["two", "words"]);
    assert_eq!(line.words()[0].confidence(), 0.5);
    assert_eq!(line.words()[0].corners(), whole.corners());
    Ok(())
}

#[test]
fn a_blank_long_or_controlling_text_is_refused() -> Result<(), ReadingError> {
    let long = "a".repeat(LONGEST_WORD + 1);
    for text in ["", "  ", "a\u{7}b", "a\nb", long.as_str()] {
        assert_eq!(word(text), Err(ReadingError::Text), "{text:?}");
    }
    assert!(line(&long, Vec::new()).is_ok());
    let long = "a".repeat(LONGEST_LINE + 1);
    assert_eq!(line(&long, Vec::new()), Err(ReadingError::Text));
    Ok(())
}

#[test]
fn a_confidence_outside_0_to_1_is_refused() -> Result<(), ReadingError> {
    for confidence in [-0.1, 1.1, f32::NAN] {
        let refused = Span::word("a".to_owned(), corners()?, confidence);
        assert_eq!(refused, Err(ReadingError::Confidence));
    }
    Ok(())
}

#[test]
fn more_lines_or_words_than_the_most_are_refused() -> Result<(), ReadingError> {
    let words = vec![word("a")?; MOST_WORDS + 1];
    let refused = Reading::new(vec![line("a", words)?]);
    assert_eq!(refused, Err(ReadingError::TooMuch));
    let refused = Reading::new(vec![line("a", Vec::new())?; MOST_WORDS + 1]);
    assert_eq!(refused, Err(ReadingError::TooMuch));
    Ok(())
}

#[test]
fn debug_shows_no_text() -> Result<(), ReadingError> {
    let line = line("secret", vec![word("secret")?])?;
    let reading = Reading::new(vec![line.clone()])?;
    let shown = format!("{line:?} {:?} {reading:?}", line.words());
    assert!(!shown.contains("secret"), "{shown}");
    Ok(())
}
