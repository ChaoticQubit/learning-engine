use contract::{PageView, PageWord};

use crate::selection::{Point, Selection, Step};

/// A tap may wander this far, as a fraction of the page, and still be a tap.
const TAP: f64 = 0.03;

fn strayed(from: Point, at: Point) -> bool {
    (from.x - at.x).hypot(from.y - at.y) >= TAP
}

/// Half of the 24 points a finger needs: a word this near to it is meant.
const FINGER: f64 = 12.0;

/// How far a finger reaches from where it comes down, in fractions of a page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach {
    pub x: f64,
    pub y: f64,
}

impl Reach {
    /// The reach on a page shown `width` by `height` points.
    pub fn on(width: f64, height: f64) -> Self {
        Self {
            x: FINGER / width,
            y: FINGER / height,
        }
    }

    /// The word nearest to `at`, if the finger reaches it.
    fn word(self, page: &PageView, at: Point) -> Option<usize> {
        let far = |word: &PageWord| {
            let place = word.place;
            let across = at.x - at.x.clamp(place.left(), place.right());
            let down = at.y - at.y.clamp(place.top(), place.bottom());
            (across / self.x).hypot(down / self.y)
        };
        let measured = page.words.iter().map(far).enumerate();
        let (index, far) = measured.min_by(|a, b| a.1.total_cmp(&b.1))?;
        (far <= 1.0).then_some(index)
    }
}

/// How far a pointer on the page is in choosing words.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Hold {
    #[default]
    Free,
    /// Words follow the pointer, from this point on.
    Dragging(Point),
    /// A finger is down and may still turn out to scroll.
    Tapping(Point),
}

/// The words chosen on a page, and the pointer that is choosing them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Picking {
    selection: Option<Selection>,
    hold: Hold,
}

impl Picking {
    pub fn selection(self) -> Option<Selection> {
        self.selection
    }

    /// The selection once no drag is changing it.
    pub fn settled(self) -> Option<Selection> {
        match self.hold {
            Hold::Dragging(_) => None,
            Hold::Free | Hold::Tapping(_) => self.selection,
        }
    }

    pub fn dragging(self) -> bool {
        matches!(self.hold, Hold::Dragging(_))
    }

    /// Whether a finger is down that has neither scrolled nor rested.
    pub fn tapping(self) -> bool {
        matches!(self.hold, Hold::Tapping(_))
    }

    /// A mouse drags at once. A finger may still scroll, so it drags only once
    /// it has rested.
    #[must_use]
    pub fn press(self, page: &PageView, at: Point, touch: bool) -> Self {
        if !touch {
            let selection = Selection::drag(page, at, at);
            let hold = Hold::Dragging(at);
            return Self { selection, hold };
        }
        let hold = Hold::Tapping(at);
        Self { hold, ..self }
    }

    /// The finger has rested where it came down, long enough to pick.
    #[must_use]
    pub fn held(self, page: &PageView, reach: Reach) -> Self {
        let Hold::Tapping(at) = self.hold else {
            return self;
        };
        let meant = reach.word(page, at);
        let selection = meant.and_then(|word| Selection::word(page, word));
        let hold = selection.map_or(Hold::Free, |_| Hold::Dragging(at));
        Self { selection, hold }
    }

    #[must_use]
    pub fn over(self, page: &PageView, at: Point) -> Self {
        match self.hold {
            Hold::Dragging(from) => {
                let selection = Selection::drag(page, from, at).or(self.selection);
                Self { selection, ..self }
            }
            Hold::Tapping(from) if strayed(from, at) => {
                let hold = Hold::Free;
                Self { hold, ..self }
            }
            Hold::Tapping(_) | Hold::Free => self,
        }
    }

    /// A tap takes the word the finger meant, and lets a chosen one go.
    #[must_use]
    pub fn release(self, page: &PageView, at: Point, reach: Reach) -> Self {
        let chosen = |word: &usize| self.selection.is_some_and(|held| held.contains(*word));
        let selection = match self.hold {
            Hold::Tapping(from) if !strayed(from, at) => {
                let meant = reach.word(page, at).filter(|word| !chosen(word));
                meant.and_then(|word| Selection::word(page, word))
            }
            Hold::Tapping(_) | Hold::Free => self.selection,
            Hold::Dragging(_) => self.over(page, at).selection,
        };
        let hold = Hold::Free;
        Self { selection, hold }
    }

    /// The browser took the pointer, to scroll.
    #[must_use]
    pub fn cancel(self) -> Self {
        let hold = Hold::Free;
        Self { hold, ..self }
    }

    /// The one word at `index`, chosen.
    #[must_use]
    pub fn at(page: &PageView, index: usize) -> Self {
        let selection = Selection::word(page, index);
        let hold = Hold::Free;
        Self { selection, hold }
    }

    /// One step with the keyboard. The first takes the first word.
    #[must_use]
    pub fn step(self, page: &PageView, step: Step) -> Self {
        let selection = match self.selection {
            Some(chosen) => Some(chosen.step(page, step)),
            None => Selection::word(page, 0),
        };
        let hold = Hold::Free;
        Self { selection, hold }
    }
}
