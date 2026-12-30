use gateway_pdf::Frame;

use crate::Refusal;
use crate::area::Area;
use crate::chains::Chain;
use crate::picture::Sides;

/// The room of a cover around its words, as a share of the height of the
/// letters, and the least of it in pixels.
const ROOM: f32 = 0.25;
const LEAST_ROOM: f32 = 2.0;

/// The room in points that a caller may add around a cover.
const SPARE: f32 = 2.0;

/// Where a label stands, in points of the page: what covers it, and the rows
/// of words that are covered.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    cover: Frame,
    rows: Vec<Area>,
}

impl Place {
    pub(crate) fn of(run: &Chain, sides: Sides) -> Option<Self> {
        let room = (run.tall * ROOM).max(LEAST_ROOM);
        let on_page = |area: &Area| sides.on_page(*area);
        let rows: Option<Vec<Frame>> = run.rows.iter().map(on_page).collect();
        Some(Self {
            cover: on_page(&run.around().grown(room, room))?,
            rows: rows?.into_iter().map(Area::of).collect(),
        })
    }

    /// The frame that hides the label.
    pub fn cover(&self) -> Frame {
        self.cover
    }

    /// One place that holds both, if their covers meet.
    pub(crate) fn with(&self, other: &Self) -> Option<Self> {
        let [one, two] = [self, other].map(|place| Area::of(place.cover));
        let around = one.with(two);
        let cover = Frame::new(around.left, around.top, around.right, around.bottom)?;
        one.overlaps(two).then(|| Self {
            cover,
            rows: [&self.rows[..], &other.rows].concat(),
        })
    }

    fn reaches_into(&self, other: &Self) -> bool {
        let reach = Area::of(self.cover).grown(SPARE, SPARE);
        other.rows.iter().any(|&row| reach.overlaps(row))
    }
}

/// Refuses both of two labels when the cover of one reaches into the words of
/// the other.
pub(crate) fn apart(places: Vec<Result<Place, Refusal>>) -> Vec<Result<Place, Refusal>> {
    let mut crowded = vec![false; places.len()];
    for (at, one) in places.iter().enumerate() {
        for (other, two) in places.iter().enumerate() {
            let (Ok(one), Ok(two)) = (one, two) else {
                continue;
            };
            if other != at && one.reaches_into(two) {
                (crowded[at], crowded[other]) = (true, true);
            }
        }
    }
    let judged = places.into_iter().zip(crowded);
    judged
        .map(|(place, crowded)| {
            place.and_then(|place| (!crowded).then_some(place).ok_or(Refusal::Crowded))
        })
        .collect()
}
