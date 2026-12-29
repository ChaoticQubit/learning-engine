use std::time::Duration;

/// Every limit the finder judges by. Lengths in pixels are those of the small
/// picture that frames are compared on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thresholds {
    /// Sharpness leaves out one of so many parts of a side at each edge.
    pub edge_parts: usize,
    /// The longest side a frame is made smaller to before it is compared.
    pub compared_side: u32,
    /// Half the width along a line whose mean is taken from each pixel.
    pub line_window: usize,
    /// Columns and rows of the tiles that are compared one by one.
    pub tiles: (usize, usize),
    /// The least grey deviation of a tile that holds something to compare.
    pub tile_detail: f32,
    /// The least correlation at which two tiles show the same thing.
    pub tile_match: f32,
    /// How far a tile is searched for around where it is expected.
    pub reach: usize,
    /// The share of matching tiles at which a frame is still after another.
    pub still_share: f32,
    /// The share of matching tiles at which two frames show one page.
    pub same_page_share: f32,
    /// The most tiles that may differ between two frames of one page.
    pub most_differing_tiles: u16,
    /// The reach between two stretches, after which the page may lie elsewhere.
    pub joining_reach: usize,
    /// The least time a page lies still for a stretch that is not weak.
    pub shortest_still: Duration,
    /// The longest time without rest between two stretches that is a turn.
    pub longest_turn: Duration,
    /// The part of the middle sharpness of all stretches below which one is
    /// blurred.
    pub blurred_share: f64,
    /// The sharpness below which a stretch is blurred whatever the others are.
    pub least_sharpness: f64,
    /// How far apart two moments of a stretch are at least.
    pub moments_apart: Duration,
}

impl Default for Thresholds {
    fn default() -> Self {
        Self {
            edge_parts: 8,
            compared_side: 240,
            line_window: 4,
            tiles: (5, 8),
            tile_detail: 4.0,
            tile_match: 0.6,
            reach: 4,
            still_share: 0.8,
            same_page_share: 0.6,
            most_differing_tiles: 5,
            joining_reach: 12,
            shortest_still: Duration::from_millis(500),
            longest_turn: Duration::from_millis(1500),
            blurred_share: 0.5,
            least_sharpness: 10.0,
            moments_apart: Duration::from_millis(300),
        }
    }
}
