/// What a caller may hand in at most, and at least.
pub(crate) mod limit {
    pub(crate) const PIXELS: u64 = 12_000_000;
    pub(crate) const SHORTEST_SIDE: u32 = 32;
    pub(crate) const WORDS: usize = 4_000;
    pub(crate) const CORNER: f32 = 100_000.0;
    pub(crate) const FRAMES: usize = 3;
    pub(crate) const PAGE_WORDS: usize = 20_000;
}

/// How the paper behind the print is told apart from the print.
pub(crate) mod paper {
    /// The share of a line box that the small letters are high.
    pub(crate) const LETTER_OF_BOX: f32 = 0.42;
    pub(crate) const BLOCK_IN_LETTERS: f32 = 1.5;
    pub(crate) const SMALLEST_BLOCK: usize = 8;
    pub(crate) const BRIGHT_SHARE_OF_BLOCK: f32 = 0.85;
    pub(crate) const SMOOTHING_SHARE: f32 = 0.6;
    /// Red, green and blue in the brightness of a pixel.
    pub(crate) const LIGHT: [f32; 3] = [0.35, 0.5, 0.15];
}

/// How the slope of the lines of text is measured and taken out. All sizes
/// are in heights of a read word box.
pub(crate) mod flat {
    pub(crate) const FINE_SHRINK: f32 = 0.62;
    pub(crate) const HALF_WIDTH: f32 = 2.4;
    pub(crate) const HALF_HEIGHT: f32 = 1.6;
    pub(crate) const STEP_ALONG_LINE: f32 = 1.2;
    pub(crate) const SHORTEST_LINE: f32 = 3.0;
    pub(crate) const SMALLEST_BOX: f32 = 4.0;
    pub(crate) const SLOPE_STEP: f32 = 0.02;
    pub(crate) const SLOPE_STEPS: i16 = 22;
    pub(crate) const FINE_SLOPE_STEP: f32 = 0.005;
    pub(crate) const FINE_SLOPE_STEPS: i16 = 4;
    pub(crate) const DARKEST_COUNTED: f32 = 0.6;
    pub(crate) const MOST_WEIGHT: f32 = 6.0;
    pub(crate) const GRID: [f32; 2] = [0.6, 2.0];
    pub(crate) const REACH: [f32; 2] = [1.6, 4.0];
    /// A grid point looks further until the slopes around it weigh this much.
    pub(crate) const ENOUGH_WEIGHT: f32 = 3.0;
    pub(crate) const WIDEST_REACH: f32 = 40.0;
    pub(crate) const REACH_GROWTH: f32 = 1.5;
    /// The middle share of the weighed slopes that is averaged.
    pub(crate) const MIDDLE: [f32; 2] = [0.25, 0.75];
    pub(crate) const ROW_STEP: usize = 4;
}
