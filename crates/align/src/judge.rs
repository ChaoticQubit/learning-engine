use std::ops::Range;

use crate::choose::Judged;
use crate::letters::Letters;
use crate::matching::matched;
use crate::passage::Heard;
use crate::spread::Spread;

/// The fewest letters a second page must add to be one of the pages shown.
const LEAST_GAIN: usize = 40;
/// And the smallest part of the reading, as one in so many letters.
const GAIN_IN: usize = 10;

/// How much of a reading one page holds, or two that follow each other where a
/// good part of it is on neither page alone.
pub(crate) struct Judge<'a> {
    pub(crate) pages: &'a [Box<str>],
    pub(crate) read: Letters,
    pub(crate) words: usize,
}

impl Judge<'_> {
    pub(crate) fn page(&self, page: u32) -> Judged {
        let at = page as usize;
        let alone = self.on(at..at + 1);
        let gain = LEAST_GAIN.max(self.read.signs.len() / GAIN_IN);
        if alone.same < gain || self.read.signs.len() < alone.same + gain {
            return alone;
        }
        let before = at.checked_sub(1).map(|before| before..at + 1);
        let after = (at + 2 <= self.pages.len()).then_some(at..at + 2);
        let both = before.into_iter().chain(after).map(|both| self.on(both));
        let best = both.max_by_key(|judged| judged.same);
        match best {
            Some(best) if best.same >= alone.same + gain => best,
            _ => alone,
        }
    }

    fn on(&self, pages: Range<usize>) -> Judged {
        let on = Spread::new(&self.pages[pages.clone()]);
        let places = matched(&self.read.signs, &on.letters.signs);
        let mut same = [0, 0];
        for (&sign, place) in self.read.signs.iter().zip(&places) {
            if let Some(at) = place.filter(|&at| on.letters.signs[at] == sign) {
                same[on.place(at).0] += 1;
            }
        }
        let most = usize::from(same[1] > same[0]);
        Judged {
            page: (pages.start + most) as u32,
            first: pages.start as u32,
            end: pages.end as u32,
            same: same[0] + same[1],
            heard: Heard::all(self.words, &self.read, &on, &places),
        }
    }
}
