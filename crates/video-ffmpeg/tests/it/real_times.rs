//! Each frame of the video shows its own number as eight blocks, black or
//! white, and is shown at a time that is not on any grid.

use std::path::Path;
use std::time::Duration;

use contract::LongestSide;
use gateway_video::{Sampling, Video, VideoReader};

use crate::clips::{Folder, videos};

const SIDE: usize = 128;
const HIGH: usize = 32;
const COUNT: usize = 60;
/// Ticks of the time of a video in one second.
const TICKS: u64 = 90_000;

/// The time of frame `number`, with a gap of three seconds after frame 30.
fn shown_at(number: u64) -> u64 {
    let gap = if number > 30 { 3 * TICKS } else { 0 };
    number * 9_000 + number % 5 * 2_003 + gap
}

fn numbered(folder: &Folder, coding: &str, name: &str) -> std::path::PathBuf {
    let frames: Vec<u8> = (0..COUNT)
        .flat_map(|number| {
            let row = (0..SIDE).map(move |x| if number >> (x / 16) & 1 == 1 { 255 } else { 0 });
            row.cycle().take(SIDE * HIGH)
        })
        .collect();
    let times = "settb=1/90000,setpts=N*9000+mod(N\\,5)*2003+if(gt(N\\,30)\\,270000\\,0)";
    let input = "-f rawvideo -pix_fmt gray -s 128x32 -r 10 -i pipe:0";
    let output = "-fps_mode passthrough -enc_time_base 1/90000 -pix_fmt yuv420p -crf 10";
    let words = input.split(' ').chain(["-vf", times]);
    let words = words.chain(output.split(' ')).chain(coding.split(' '));
    folder.run(words, name, &frames)
}

/// The number that a picture of `each` bytes for a pixel shows.
fn number(pixels: &[u8], each: usize) -> usize {
    (0..8)
        .filter(|bit| pixels[(16 * SIDE + 16 * bit + 8) * each] > 127)
        .map(|bit| 1 << bit)
        .sum()
}

/// The last frame shown at or before `slot / rate`.
fn expected(slot: u64, rate: u64) -> usize {
    let last = (0..COUNT as u64)
        .take_while(|&frame| shown_at(frame) * rate <= slot * TICKS)
        .last();
    last.map_or(0, |frame| frame as usize)
}

fn sampled(video: &dyn Video, rate: u32) -> Vec<(Duration, usize)> {
    let side = LongestSide::new(SIDE as u32).expect("a side");
    let wanted = Sampling::new(rate, side).expect("a sampling");
    video
        .frames(wanted)
        .map(|frame| frame.expect("a frame"))
        .map(|(at, grey)| (at, number(grey.pixels(), 1)))
        .collect()
}

fn assert_each_time_leads_back(path: &Path, rate: u32, every: usize) {
    let video = videos().open(path).expect("a video");
    let found = sampled(video.as_ref(), rate);

    let numbers: Vec<_> = found.iter().map(|&(_, number)| number).collect();
    let right: Vec<_> = (0..found.len() as u64)
        .map(|slot| expected(slot, u64::from(rate)))
        .collect();
    assert_eq!(numbers, right, "{rate} for each second of {path:?}");
    let seconds = video.length().as_secs_f64();
    assert!(found.len() as f64 >= (seconds - 0.5) * f64::from(rate));
    for &(at, shown) in found.iter().step_by(every) {
        let still = video.still(at).expect("a still");

        assert_eq!(number(still.pixels(), 4), shown, "{at:?} of {path:?}");
    }
}

#[test]
#[ignore = "needs ffmpeg and ffprobe"]
fn every_time_of_a_frame_leads_back_to_the_same_picture() {
    let folder = Folder::new();
    let one_key = numbered(&folder, "-c:v libx264 -g 250 -bf 3", "one.mp4");
    let many_keys = numbered(&folder, "-c:v libx264 -g 8 -bf 3", "many.mp4");
    let webm = numbered(&folder, "-c:v libvpx-vp9 -b:v 0 -g 25", "nine.webm");

    for path in [one_key, many_keys, webm] {
        assert_each_time_leads_back(&path, 3, 1);
        assert_each_time_leads_back(&path, 7, 1);
        assert_each_time_leads_back(&path, 30, 11);
    }
}

#[test]
#[ignore = "needs ffmpeg and ffprobe"]
fn a_picture_that_starts_after_the_sound_keeps_its_times() {
    let folder = Folder::new();
    let picture = numbered(&folder, "-c:v libx264 -g 250", "picture.mp4");
    let words = "-itsoffset 0.7 -i IN -f lavfi -i sine=duration=11 -c:v copy -c:a aac";
    let late = folder.remake(&picture, words, "late.mp4");

    let video = videos().open(&late).expect("a video");
    let found = sampled(video.as_ref(), 7);

    assert_eq!(found[0].1, 0);
    assert!(found.len() > 60, "{}", found.len());
    for &(at, shown) in found.iter().step_by(3) {
        let still = video.still(at).expect("a still");

        assert_eq!(number(still.pixels(), 4), shown, "{at:?}");
    }
}
