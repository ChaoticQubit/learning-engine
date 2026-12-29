use std::error::Error;

use gateway_ocr::{Languages, Pixels, Reading, Span, TextReader};
use ocr_apple::AppleReader;

use crate::page::{BLOCK, Page, noise};

type Outcome = Result<(), Box<dyn Error>>;

const FIRST: &str = "PLEASE READ EVERY LINE";
const SECOND: &str = "ANOTHER ROW OF WORDS";

fn read(pixels: Pixels<'_>) -> Result<Reading, Box<dyn Error>> {
    Ok(AppleReader::default().read(pixels, &Languages::default())?)
}

fn words(reading: &Reading) -> Vec<&Span> {
    reading
        .lines()
        .iter()
        .flat_map(|line| line.words())
        .collect()
}

fn texts(reading: &Reading) -> Vec<String> {
    let upper = |word: &&Span| word.text().to_uppercase();
    words(reading).iter().map(upper).collect()
}

fn expected(lines: &[&str]) -> Vec<String> {
    let words = lines.iter().flat_map(|line| line.split(' '));
    words.map(str::to_owned).collect()
}

fn two_lines() -> Page {
    Page::blank()
        .write(FIRST, (100, 150))
        .write(SECOND, (100, 350))
}

#[test]
fn words_are_read_with_their_places() -> Outcome {
    let reading = read(Pixels::from(&two_lines().grey()?))?;
    assert_eq!(texts(&reading), expected(&[FIRST, SECOND]));
    let [top_left, top_right, bottom_right, bottom_left] = words(&reading)[1].corners().points();
    let (left, right) = (
        100.0 + 7.0 * 6.0 * BLOCK as f32,
        100.0 + 11.0 * 6.0 * BLOCK as f32,
    );
    let (top, bottom) = (150.0, 150.0 + 7.0 * BLOCK as f32);
    let near = |point: [f32; 2], x: f32, y: f32| {
        (point[0] - x).abs() < 25.0 && (point[1] - y).abs() < 20.0
    };
    assert!(near(top_left, left, top), "{top_left:?}");
    assert!(near(top_right, right, top), "{top_right:?}");
    assert!(near(bottom_right, right, bottom), "{bottom_right:?}");
    assert!(near(bottom_left, left, bottom), "{bottom_left:?}");
    let sure = words(&reading).iter().all(|word| word.confidence() > 0.0);
    assert!(sure);
    Ok(())
}

#[test]
fn a_colour_picture_reads_as_a_grey_one_does() -> Outcome {
    let reading = read(Pixels::from(&two_lines().colour()?))?;
    assert_eq!(texts(&reading), expected(&[FIRST, SECOND]));
    Ok(())
}

#[test]
fn a_turned_page_gives_turned_corners() -> Outcome {
    let reading = read(Pixels::from(&two_lines().turned(6.0).grey()?))?;
    assert_eq!(texts(&reading), expected(&[FIRST, SECOND]));
    let [top_left, top_right, ..] = reading.lines()[0].whole().corners().points();
    let drop = top_right[1] - top_left[1];
    assert!((40.0..150.0).contains(&drop), "{drop}");
    Ok(())
}

#[test]
fn two_columns_stay_apart() -> Outcome {
    let columns = [("GREEN APPLES", 80), ("WINTER NIGHT", 820)];
    let below = [("SWEET PEARS", 80), ("SUMMER MORNING", 820)];
    let mut page = Page::blank();
    for (text, left) in columns {
        page = page.write(text, (left, 150));
    }
    for (text, left) in below {
        page = page.write(text, (left, 240));
    }
    let reading = read(Pixels::from(&page.grey()?))?;
    let mut found = texts(&reading);
    found.sort();
    let mut all = expected(&[columns[0].0, columns[1].0, below[0].0, below[1].0]);
    all.sort();
    assert_eq!(found, all);
    for line in reading.lines() {
        let [top_left, top_right, ..] = line.whole().corners().points();
        assert!(top_right[0] < 700.0 || top_left[0] > 700.0);
    }
    Ok(())
}

#[test]
fn an_empty_page_has_no_lines() -> Outcome {
    let reading = read(Pixels::from(&Page::blank().grey()?))?;
    assert_eq!(reading, Reading::default());
    Ok(())
}

#[test]
fn noise_gives_next_to_nothing() -> Outcome {
    let reading = read(Pixels::from(&noise()?))?;
    assert!(words(&reading).len() < 5, "{}", words(&reading).len());
    Ok(())
}
