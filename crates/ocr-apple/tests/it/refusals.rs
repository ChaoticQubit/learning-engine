use std::error::Error;
use std::time::{Duration, Instant};

use contract::{Grey, Picture};
use gateway_ocr::{Languages, MOST_SIDE, OcrError, Pixels, Reading, TextReader};
use ocr_apple::AppleReader;

use crate::page::Page;

type Outcome = Result<(), Box<dyn Error>>;

#[test]
fn a_picture_past_the_limit_is_too_large() -> Outcome {
    let picture = Picture::<Grey>::new(MOST_SIDE + 1, 1, vec![0; MOST_SIDE as usize + 1])?;
    let read = AppleReader::default().read(Pixels::from(&picture), &Languages::default());
    assert_eq!(read, Err(OcrError::TooLarge));
    Ok(())
}

#[test]
fn a_picture_of_one_pixel_is_no_crash() -> Outcome {
    let picture = Picture::<Grey>::new(1, 1, vec![0])?;
    let read = AppleReader::default().read(Pixels::from(&picture), &Languages::default());
    let nothing = read.map_or_else(
        |error| error == OcrError::Unreadable,
        |r| r == Reading::default(),
    );
    assert!(nothing);
    Ok(())
}

#[test]
fn a_language_that_is_not_read_here_is_said() -> Outcome {
    let languages = Languages::new(vec!["en-US".to_owned(), "tlh".to_owned()])?;
    let page = Page::blank().grey()?;
    let read = AppleReader::default().read(Pixels::from(&page), &languages);
    assert_eq!(read, Err(OcrError::UnknownLanguage));
    Ok(())
}

#[test]
fn a_reading_past_its_time_gives_up_and_another_reader_reads_on() -> Outcome {
    let page = Page::blank().write("STILL HERE", (100, 100)).grey()?;
    let reader = AppleReader::new(Duration::from_millis(1));
    let started = Instant::now();
    for _ in 0..3 {
        let read = reader.read(Pixels::from(&page), &Languages::default());
        assert_eq!(read, Err(OcrError::TooSlow));
    }
    assert!(started.elapsed() < Duration::from_secs(5));
    let read = AppleReader::default().read(Pixels::from(&page), &Languages::default());
    assert!(read.is_ok_and(|reading| !reading.lines().is_empty()));
    Ok(())
}

#[test]
fn warming_up_and_then_reading_works() -> Outcome {
    let reader = AppleReader::default();
    reader.warm_up()?;
    let page = Page::blank().write("STILL HERE", (100, 100)).grey()?;
    let read = reader.read(Pixels::from(&page), &Languages::default())?;
    assert!(!read.lines().is_empty());
    Ok(())
}
