use std::time::Duration;

use capture::{Finder, Stretch, Thresholds};
use contract::{Grey, Picture};

const SIDE: u32 = 64;
const STEP: Duration = Duration::from_millis(100);

/// Upright stripes. The more they differ from grey, the sharper the frame.
fn stripes(contrast: u8) -> Picture<Grey> {
    let pixels = (0..SIDE * SIDE)
        .map(|at| {
            if at % SIDE / 4 % 2 == 0 {
                128 - contrast
            } else {
                128 + contrast
            }
        })
        .collect();
    Picture::new(SIDE, SIDE, pixels).expect("a square of stripes")
}

fn given(frames: u32, contrast: impl Fn(u32) -> u8) -> Vec<Stretch> {
    let mut finder = Finder::new(Thresholds::default());
    for step in 0..frames {
        finder
            .push(STEP * step, &stripes(contrast(step)))
            .expect("a frame in order");
    }
    finder.finish()
}

#[test]
fn the_sharpest_frame_is_the_first_moment() {
    let found = given(20, |step| if step == 13 { 90 } else { 40 });

    assert_eq!(found[0].moments[0].at, STEP * 13);
    assert!(found[0].moments[0].sharpness > found[0].moments[1].sharpness);
}

#[test]
fn a_very_long_video_keeps_three_moments_apart() {
    let found = given(300, |_| 60);

    assert_eq!(found.len(), 1);
    let mut times: Vec<_> = found[0].moments.iter().map(|best| best.at).collect();
    times.sort();
    assert_eq!(times.len(), 3);
    assert!(times.windows(2).all(|pair| pair[1] - pair[0] >= STEP * 3));
}

#[test]
fn a_picture_that_gets_sharper_still_leaves_three_moments() {
    let found = given(20, |step| 40 + u8::try_from(step).expect("a small step"));

    let times: Vec<_> = found[0].moments.iter().map(|best| best.at).collect();
    assert_eq!(times, [STEP * 19, STEP * 16, STEP * 13]);
}

#[test]
fn an_empty_video_has_no_stretch() {
    assert_eq!(given(0, |_| 0), []);
}
