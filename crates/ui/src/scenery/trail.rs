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
