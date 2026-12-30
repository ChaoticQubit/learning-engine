use std::fs;
use std::time::Duration;

use contract::LongestSide;
use gateway_ocr::{Languages, Pixels, TextReader};
use gateway_video::{Sampling, Video, VideoError, VideoReader};
use testkit_film::{DrawnReader, DrawnVideos, Shot, drawn_text, film};

fn opened(bytes: &[u8]) -> Result<Box<dyn Video>, VideoError> {
    let folder = tempfile::tempdir().expect("a folder");
    let file = folder.path().join("film");
    fs::write(&file, bytes).expect("a file");
    DrawnVideos.open(&file)
}

fn shot(page: u32) -> Shot {
    Shot {
        page,
        tenths: 1,
        ..Shot::default()
    }
}

fn wanted(per_second: u32, side: u32) -> Sampling {
    let side = LongestSide::new(side).expect("a side");
    Sampling::new(per_second, side).expect("a sampling")
}

#[test]
fn each_page_is_read_as_itself() {
    for page in 0..20 {
        let video = opened(&film(&[shot(page)])).unwrap();
        let still = video.still(Duration::ZERO).unwrap();
        let read = DrawnReader.read(Pixels::Colour(&still), &Languages::default());
        let read = read.unwrap();
        let lines: Vec<&str> = read
            .lines()
            .iter()
            .map(|line| line.whole().text())
            .collect();
        let drawn = drawn_text(page);
        let same = lines
            .join(" ")
            .split_whitespace()
            .eq(drawn.split_whitespace());
        assert!(same, "page {page}");
    }
}

#[test]
#[should_panic(expected = "the paper tells 20 pages apart")]
fn a_page_that_the_paper_cannot_tell_is_not_filmed() {
    film(&[shot(20)]);
}

#[test]
fn a_file_with_such_a_page_is_damaged() {
    let file = "drawn\n20 1\n";
    assert_eq!(opened(file.as_bytes()).err(), Some(VideoError::Damaged));
}

#[test]
fn a_video_gives_ten_frames_a_second_and_is_not_made_larger() {
    let video = opened(&film(&[shot(1), shot(2)])).unwrap();
    let frames: Vec<_> = video.frames(wanted(10, 960)).map(Result::unwrap).collect();
    let times: Vec<u128> = frames.iter().map(|(at, _)| at.as_millis()).collect();
    assert_eq!(times, [0, 100, 200, 300, 400, 500]);
    let sizes = frames.iter().map(|(_, one)| (one.width(), one.height()));
    assert!(sizes.into_iter().all(|size| size == (450, 280)));
}

#[test]
#[should_panic(expected = "drawn at ten frames a second")]
fn another_rate_is_refused() {
    drop(opened(&film(&[shot(1)])).unwrap().frames(wanted(1, 960)));
}

#[test]
#[should_panic(expected = "drawn with a longest side of 450")]
fn smaller_frames_are_refused() {
    drop(opened(&film(&[shot(1)])).unwrap().frames(wanted(10, 100)));
}
