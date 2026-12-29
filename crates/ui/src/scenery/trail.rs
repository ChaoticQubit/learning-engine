/// A place in a scene, as shares of its width and height from the top left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub x: f64,
    pub y: f64,
}

impl Spot {
    /// The distances from the left and the top, as the page takes them.
    pub fn shares(self) -> (String, String) {
        let share = |of: f64| format!("{:.1}%", of * 100.0);
        (share(self.x), share(self.y))
    }
}

const LOW: f64 = 0.76;
const HIGH: f64 = 0.44;
const LAMPS: [(f64, f64); 6] = [
    (0.34, LOW),
    (0.454, HIGH),
    (0.568, LOW),
    (0.682, HIGH),
    (0.796, LOW),
    (0.91, HIGH),
];

/// Where the lamp of the stop `index` stands. There is room for six.
pub fn today_spot(index: usize) -> Spot {
    let (x, y) = LAMPS[index.min(LAMPS.len() - 1)];
    Spot { x, y }
}

/// The way of Today, from the left edge past every lamp to the house.
pub fn today_trail() -> Vec<(f64, f64)> {
    let mut trail = vec![(0.0, 0.78), (0.14, 0.77), (0.26, 0.76)];
    trail.extend(LAMPS);
    trail.extend([(0.955, 0.42), (1.0, 0.41)]);
    trail
}

/// The most lamps one stretch of the way holds.
pub(crate) const STRETCH: usize = 6;
/// The house at the end of a round, and where the walker ends.
pub(crate) const HOUSE: Spot = Spot { x: 0.955, y: 0.66 };
const FIRST: f64 = 0.22;
const LAST: f64 = 0.88;
const HEIGHTS: [f64; STRETCH] = [0.62, 0.56, 0.64, 0.54, 0.62, 0.58];

/// Where lamp `at` of `of` stands on the way of a round.
pub fn round_spot(at: usize, of: usize) -> Spot {
    let share = if of > 1 {
        at as f64 / (of - 1) as f64
    } else {
        0.5
    };
    Spot {
        x: FIRST + (LAST - FIRST) * share,
        y: HEIGHTS[at % STRETCH],
    }
}

/// The way of a round, from the left edge past `of` lamps to the house.
pub fn round_trail(of: usize) -> Vec<(f64, f64)> {
    let mut trail = vec![(0.0, 0.66), (FIRST - 0.07, 0.64)];
    trail.extend(
        (0..of)
            .map(|at| round_spot(at, of))
            .map(|spot| (spot.x, spot.y)),
    );
    trail.extend([(HOUSE.x, HOUSE.y), (1.0, 0.64)]);
    trail
}
