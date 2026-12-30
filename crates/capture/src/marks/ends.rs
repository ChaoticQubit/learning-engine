use super::follow::Follow;
use super::ink::Ink;
use super::numbers::ends as number;
use super::upright::Upright;

/// The ink around the two ends of an upright stroke.
pub(crate) struct Ends<'a> {
    pub(crate) ink: &'a Ink,
    pub(crate) stroke: &'a Upright,
    pub(crate) letter: f32,
}

impl Ends<'_> {
    /// How much ink lies just to the right of the ends, against just to the
    /// left. It is positive where the print lies to the right.
    pub(crate) fn lean(&self) -> f32 {
        self.touching(1.0) - self.touching(-1.0)
    }

    /// How long the bar at each end is, in letter heights: top right, top
    /// left, foot right, foot left.
    pub(crate) fn bars(&self) -> [f32; 4] {
        let (top, foot) = (self.stroke.top, self.stroke.foot);
        [(top, 1.0), (top, -1.0), (foot, 1.0), (foot, -1.0)].map(|(row, way)| self.bar(row, way))
    }

    fn touching(&self, way: f32) -> f32 {
        let step = number::PROBE_STEP * self.letter;
        [self.stroke.top, self.stroke.foot]
            .iter()
            .map(|&row| {
                let x = self.stroke.column(row);
                (-number::PROBE_ROWS..=number::PROBE_ROWS)
                    .map(|d| {
                        let y = row + f32::from(d) * step;
                        let [from, to] = number::PROBE_COLUMNS;
                        let beside = (from..to).map(|e| x + way * f32::from(e) * step);
                        beside.map(|x| self.ink.at(x, y)).sum::<f32>() / f32::from(to - from)
                    })
                    .fold(0.0, f32::max)
            })
            .sum()
    }

    fn bar(&self, row: f32, way: f32) -> f32 {
        let longest = (-number::STARTS..=number::STARTS)
            .map(|d| {
                self.follow(
                    row,
                    way,
                    row + f32::from(d) * number::START_STEP * self.letter,
                )
            })
            .fold(0.0, f32::max);
        longest / self.letter
    }

    fn follow(&self, row: f32, way: f32, start: f32) -> f32 {
        let letter = self.letter;
        let side = number::SIDE * letter;
        let rule = Follow {
            from: number::FROM * letter,
            far: number::FAR * letter,
            wander: number::WANDER,
            seen: number::SEEN,
            gap: number::BREAK * letter,
        };
        rule.reach(start, |u, v| {
            let x = self.stroke.column(row) + way * u;
            let beside = self.ink.at(x, v - side).max(self.ink.at(x, v + side));
            self.ink.at(x, v) - beside
        })
    }
}
