use std::time::Duration;

/// Every limit the finder judges by. Lengths in pixels are those of the small
/// picture that frames are compared on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thresholds {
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
    /// How far apart two moments of a stretch are at least.
    pub moments_apart: Duration,
}

impl Default for Thresholds {
    fn default() -> Self {
        Self {
            compared_side: 240,
            line_window: 4,
            tiles: (5, 8),
            tile_detail: 4.0,
            tile_match: 0.6,
            reach: 4,
            still_share: 0.8,
            same_page_share: 0.6,
            moments_apart: Duration::from_millis(300),
        }
    }
}
