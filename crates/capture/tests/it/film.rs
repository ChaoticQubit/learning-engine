use std::time::Duration;

use capture::{Finder, Stretch, Thresholds};

use crate::draw::{View, WIDTH, picture};

pub(crate) const STEP: Duration = Duration::from_millis(100);

/// A video at ten frames a second, given to a finder as it is drawn.
pub(crate) struct Film {
    finder: Finder,
    frame: i32,
}

impl Film {
    pub(crate) fn new() -> Self {
        let finder = Finder::new(Thresholds::default());
        Self { finder, frame: 0 }
    }

    pub(crate) fn frame(&mut self, page: u32, view: View) {
        let at = STEP * self.frame.cast_unsigned();
        let drawn = picture(page, view, self.frame);
        self.finder.push(at, &drawn).expect("a frame in order");
        self.frame += 1;
    }

    pub(crate) fn shown(&mut self, page: u32, frames: i32, view: impl Fn(i32) -> View) {
        for step in 0..frames {
            self.frame(page, view(step));
        }
    }

    pub(crate) fn still(&mut self, page: u32, frames: i32) {
        self.shown(page, frames, |_| View::PLAIN);
    }

    /// A hand pulls the next page over this one, which takes half a second.
    pub(crate) fn turn(&mut self, from: u32, to: u32) {
        self.shown(from, 5, |step| View {
            turned: Some((to, WIDTH.cast_signed() - (step + 1) * 50)),
            blur: 2,
            ..View::PLAIN
        });
    }

    pub(crate) fn stretches(self) -> Vec<Stretch> {
        self.finder.finish()
    }
}

/// The start and end of each stretch, in frames.
pub(crate) fn spans(stretches: &[Stretch]) -> Vec<(u128, u128)> {
    let frame = |at: Duration| at.as_millis() / STEP.as_millis();
    stretches
        .iter()
        .map(|found| (frame(found.from), frame(found.to)))
        .collect()
}
