use crate::likeness::likeness;
use crate::print::Print;
use crate::run::{Run, Seen};
use crate::{Stretch, Thresholds, Weakness};

/// The stretches that are over, and the restless frames since the last one.
#[derive(Default)]
pub(crate) struct Found {
    stretches: Vec<Stretch>,
    /// What the next stretch is held against to be joined to the last one.
    tail: Option<Print>,
    restless: Option<Stretch>,
}

impl Found {
    /// A frame that is in no still stretch.
    pub(crate) fn add_restless(&mut self, seen: &Seen, limits: &Thresholds) {
        match &mut self.restless {
            Some(open) => open.take(seen.moment(), limits.moments_apart),
            None => self.restless = Some(Stretch::start(seen.moment())),
        }
    }

    /// A run that is over. It is joined to the stretch before it when both
    /// show one page. `last` is its last frame, and none when it ended as the
    /// page changed: the frames on both sides of that change look alike, so
    /// what follows is held against the first frame of the stretch.
    pub(crate) fn add_still(&mut self, run: Run, last: Option<Print>, limits: &Thresholds) {
        let turn = !self.stretches.is_empty()
            && self
                .restless
                .as_ref()
                .is_none_or(|open| open.to - open.from < limits.longest_turn);
        if turn {
            self.restless = None;
        }
        self.report_restless();
        let mut joined = false;
        match self.stretches.last_mut() {
            Some(before)
                if self
                    .tail
                    .as_ref()
                    .is_some_and(|tail| one_page(tail, &run, limits)) =>
            {
                join(before, run.stretch, limits);
                joined = true;
            }
            _ => self.stretches.push(run.stretch),
        }
        match last {
            Some(last) => self.tail = Some(last),
            None if !joined => self.tail = Some(run.first),
            None => {}
        }
    }

    /// All stretches, each weak one marked.
    pub(crate) fn finish(mut self, limits: &Thresholds) -> Vec<Stretch> {
        self.report_restless();
        let mut sharpness: Vec<f64> = self
            .stretches
            .iter()
            .filter(|stretch| stretch.weakness.is_none())
            .map(Stretch::best)
            .collect();
        sharpness.sort_by(f64::total_cmp);
        let middle = sharpness.get(sharpness.len() / 2).copied().unwrap_or(0.0);
        let least = (middle * limits.blurred_share).max(limits.least_sharpness);
        for stretch in &mut self.stretches {
            stretch.weakness = stretch
                .weakness
                .or_else(|| weakness(stretch, least, limits));
        }
        self.stretches
    }

    fn report_restless(&mut self) {
        if let Some(mut open) = self.restless.take() {
            open.weakness = Some(Weakness::NeverStill);
            self.stretches.push(open);
            self.tail = None;
        }
    }
}

fn one_page(tail: &Print, next: &Run, limits: &Thresholds) -> bool {
    let wider = Thresholds {
        reach: limits.joining_reach,
        ..*limits
    };
    likeness(tail, &next.first, (0, 0), &wider).one_page(limits)
}

fn join(before: &mut Stretch, after: Stretch, limits: &Thresholds) {
    before.to = after.to;
    for moment in after.moments {
        crate::moments::keep(&mut before.moments, moment, limits.moments_apart);
    }
}

fn weakness(stretch: &Stretch, least: f64, limits: &Thresholds) -> Option<Weakness> {
    if stretch.to - stretch.from < limits.shortest_still {
        Some(Weakness::TooShort)
    } else if stretch.best() < least {
        Some(Weakness::Blurred)
    } else {
        None
    }
}
