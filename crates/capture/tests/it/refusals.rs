use std::time::Duration;

use capture::{CaptureError, Finder, Thresholds};
use contract::{Grey, Picture};

fn flat(width: u32, height: u32) -> Picture<Grey> {
    let pixels = vec![128; (width * height) as usize];
    Picture::new(width, height, pixels).expect("a flat frame")
}

fn at(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

#[test]
fn a_frame_of_another_size_is_refused_and_changes_nothing() {
    let mut finder = Finder::new(Thresholds::default());
    finder.push(at(0), &flat(90, 160)).unwrap();

    let refused = finder.push(at(100), &flat(160, 90));

    let size = CaptureError::SizeChanged {
        width: 160,
        height: 90,
    };
    assert_eq!(refused, Err(size));
    finder.push(at(100), &flat(90, 160)).unwrap();
    assert_eq!(finder.finish()[0].to, at(100));
}

#[test]
fn a_time_that_goes_backwards_or_stands_is_refused() {
    let mut finder = Finder::new(Thresholds::default());
    finder.push(at(500), &flat(90, 160)).unwrap();

    for given in [at(400), at(500)] {
        let refused = finder.push(given, &flat(90, 160));

        let time = CaptureError::TimeNotLater {
            last: at(500),
            given,
        };
        assert_eq!(refused, Err(time));
    }
}

#[test]
fn a_frame_too_small_to_hold_anything_is_taken() {
    let mut finder = Finder::new(Thresholds::default());

    finder.push(at(0), &flat(16, 1)).unwrap();
    finder.push(at(100), &flat(16, 1)).unwrap();

    let found = finder.finish();
    assert_eq!(found[0].moments[0].sharpness.to_bits(), 0.0_f64.to_bits());
}
