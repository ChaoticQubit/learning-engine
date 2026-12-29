/// What a caller may hand in at most, and at least.
pub(crate) mod limit {
    pub(crate) const PIXELS: u64 = 12_000_000;
    pub(crate) const SHORTEST_SIDE: u32 = 32;
    pub(crate) const WORDS: usize = 4_000;
    pub(crate) const LINES: usize = 1_000;
    /// How far outside a picture a corner may lie, in its longest sides.
    pub(crate) const OUTSIDE: f32 = 0.25;
    /// A line box taller than this share of the picture is no line of text.
    pub(crate) const BOX_OF_HEIGHT: f32 = 0.25;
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
    /// Darkness below this belongs to bare paper and shows the noise of it.
    pub(crate) const BARE: f32 = 0.1;
    pub(crate) const NOISE_GAIN: f32 = 1.2;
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
    /// A measure starts this much of its half width inside the line.
    pub(crate) const INSET: f32 = 0.7;
    /// The squared reach beyond which a slope counts for nothing.
    pub(crate) const FARTHEST: f32 = 6.0;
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

/// How the line that the letters stand on is found under a read line. Sizes
/// are in heights of a word box, unless the name says letters.
pub(crate) mod baseline {
    pub(crate) const SHORTEST_LINE: f32 = 4.0;
    pub(crate) const SAMPLE_STEP: f32 = 2.0;
    pub(crate) const ABOVE_BOX_FOOT: f32 = 2.6;
    pub(crate) const BELOW_BOX_FOOT: f32 = 2.0;
    pub(crate) const DARKEST_COUNTED: f32 = 0.7;
    /// Depth of the rows of letter feet, and of the rows below them.
    pub(crate) const FOOT_ROWS: f32 = 0.18;
    pub(crate) const UNDER_FOOT_ROWS: f32 = 0.09;
    /// Rows at the top of the small letters, and above that.
    pub(crate) const TOP_ROWS: f32 = 0.15;
    pub(crate) const OVER_TOP_ROWS: [f32; 2] = [0.14, 0.02];
    pub(crate) const TOP_WEIGHT: f32 = 1.4;
    pub(crate) const FIT_STEP: f32 = 0.25;
    /// Lines longer than this may rise, and longer than that may bend.
    pub(crate) const MAY_RISE: f32 = 3.0;
    pub(crate) const MAY_BEND: f32 = 8.0;
    pub(crate) const LETTER_HEIGHTS: [f32; 6] = [0.28, 0.32, 0.36, 0.40, 0.44, 0.48];
    /// How far a letter height may be from that of the lines around it.
    pub(crate) const AROUND: [f32; 3] = [0.94, 1.0, 1.06];
    pub(crate) const BELIEVED_AROUND: [f32; 2] = [0.6, 1.45];
    pub(crate) const FEWEST_AROUND: usize = 5;
    pub(crate) const MOST_AROUND: usize = 15;
    pub(crate) const SHIFT_STEPS: [i16; 2] = [-8, 4];
    pub(crate) const SHIFT_STEP: f32 = 0.07;
    pub(crate) const RISE_STEP: f32 = 0.1;
    pub(crate) const RISE_STEPS: i16 = 2;
    pub(crate) const BEND_STEPS: i16 = 3;
    pub(crate) const USUAL_SHIFT: f32 = -0.12;
    pub(crate) const SHIFT_COST: f32 = 0.02;
    pub(crate) const TILT_COST: f32 = 0.12;
    pub(crate) const KNOT_EVERY: f32 = 2.0;
    pub(crate) const KNOT_HALF_WIDTH: f32 = 1.5;
    pub(crate) const KNOT_STEP: f32 = 0.03;
    pub(crate) const KNOT_STEPS: i16 = 6;
    pub(crate) const KNOT_COST: f32 = 0.3;
}

/// How a thin dark line is followed below a line of text. Sizes are in letter
/// heights.
pub(crate) mod track {
    pub(crate) const FROM: f32 = 0.16;
    pub(crate) const TO: f32 = 1.25;
    pub(crate) const SHALLOWEST_TO: f32 = 0.6;
    /// The clear room that a stroke keeps above the next line of text.
    pub(crate) const ABOVE_NEXT_LINE: f32 = 1.2;
    /// How far above and below a stroke it has to be lighter.
    pub(crate) const SIDE: f32 = 0.26;
    pub(crate) const NARROWEST_SIDE: f32 = 2.0;
    pub(crate) const DOWN_STEP: f32 = 0.5;
    pub(crate) const ALONG: f32 = 0.12;
    pub(crate) const CLIP: [f32; 2] = [-0.02, 0.12];
    pub(crate) const BEND_COST: f32 = 0.03;
    /// The darkness along the baseline, for strokes that touch the letters.
    pub(crate) const NEAR_FROM: f32 = -0.1;
    pub(crate) const NEAR_TO: f32 = 0.45;
    pub(crate) const NEAR_CLIP: f32 = 0.2;
    pub(crate) const NEAR_BEND_COST: f32 = 0.1;
    pub(crate) const PAST_ENDS: f32 = 1.0;
}

/// What is measured under one word. Sizes are in letter heights.
pub(crate) mod word {
    pub(crate) const INSET: f32 = 0.25;
    pub(crate) const NOISE_GAIN: f32 = 4.0;
    pub(crate) const FAINTEST_STROKE: f32 = 0.02;
    pub(crate) const GAP_SAMPLES: usize = 3;
    pub(crate) const NEAR_GAP: f32 = 0.22;
    pub(crate) const NEAR_LOW_SHARE: f32 = 0.15;
    /// The next line of text overlaps at least this share of the shorter one.
    pub(crate) const OVERLAP: f32 = 0.15;
    pub(crate) const UNLIKE_HEIGHT: f32 = 0.6;
    pub(crate) const CLOSEST_NEXT_LINE: f32 = 1.5;
    pub(crate) const NO_NEXT_LINE: f32 = 9.0;
    pub(crate) const MIDDLE_OF_LETTERS: f32 = 0.5;
    /// The share of a line's columns that a printed rule shows in.
    pub(crate) const UNBROKEN: f32 = 0.9;
    pub(crate) const FEWEST_SAMPLES: usize = 4;
    pub(crate) const MOST_SAMPLES: [usize; 2] = [200, 80];
    pub(crate) const PAPER_SAMPLES: [usize; 2] = [24, 10];
    /// How far from a word its paper is looked at too, in heights of its box.
    pub(crate) const BESIDE: f32 = 0.1;
    /// From which to which twentieth of the pixels, by brightness, the
    /// colour behind a word is taken.
    pub(crate) const BRIGHT_PIXELS: [usize; 2] = [14, 19];
}

/// How the measures of a word speak for or against a mark.
pub(crate) mod evidence {
    pub(crate) const COVER_EVEN: f32 = 0.6;
    pub(crate) const COVER_GAIN: f32 = 5.0;
    pub(crate) const NEAR_FROM_USUAL: [f32; 2] = [0.055, 1.3];
    pub(crate) const NEAR_EVEN: [f32; 2] = [0.07, 0.18];
    pub(crate) const NEAR_GAIN: f32 = 16.0;
    pub(crate) const NEAR_AGAINST: f32 = 2.0;
    pub(crate) const NARROWEST_SPREAD: f32 = 0.02;
    /// A word narrower than this, in letters, says less.
    pub(crate) const FULL_WIDTH: f32 = 2.5;
    pub(crate) const LEAST_WEIGHT: f32 = 0.3;
    pub(crate) const WORD_LIMIT: f32 = 2.0;
    /// A stroke this far down, and alone, may belong to the next line.
    pub(crate) const DEEP: f32 = 0.8;
    pub(crate) const ABOVE_NEXT_LINE: f32 = 1.45;
    pub(crate) const DEEP_WEIGHT: f32 = 0.5;
    pub(crate) const TIED_GAP: f32 = 0.1;
    pub(crate) const GAP_EVEN: f32 = 0.03;
    pub(crate) const DEEP_GAP_EVEN: f32 = 0.1;
    pub(crate) const GAP_GAIN: f32 = 90.0;
    pub(crate) const NEAR_GAP_EVEN: f32 = 0.04;
    pub(crate) const NEAR_GAP_GAIN: f32 = 45.0;
    pub(crate) const GAP_LIMITS: [f32; 2] = [-2.5, 0.8];
    /// What a word says at most where its stroke can be no mark.
    pub(crate) const NO_MARK: f32 = -0.1;
    /// A stroke that runs this many letter heights past the text is a rule.
    pub(crate) const RULE: f32 = 5.0;
    /// Paper darker than this against the page holds print in white.
    pub(crate) const DARK_PAPER: f32 = 0.75;
    /// Print and stroke of one colour, unlike the print of the page.
    pub(crate) const COLOURED: f32 = 0.12;
    pub(crate) const SAME_COLOUR: f32 = 0.005;
}

/// How the words of a page are joined into marked runs.
pub(crate) mod run {
    /// What it costs to start or to end a run.
    pub(crate) const TURN: f32 = 0.9;
    /// Holes of at most this many words are filled, if the runs on both sides
    /// have this many times as many words together.
    pub(crate) const HOLE: usize = 1;
    pub(crate) const AROUND_HOLE: usize = 4;
    /// What a word that no frame shows counts as.
    pub(crate) const UNSEEN: f32 = -0.3;
}

/// How a stroke is followed past the ends of its line, in letter heights.
pub(crate) mod past {
    pub(crate) const OUT: f32 = 0.3;
    pub(crate) const FAR: f32 = 9.0;
    pub(crate) const BREAK: f32 = 0.8;
    /// Rows that the stroke may move from one column to the next.
    pub(crate) const WANDER: f32 = 0.75;
    pub(crate) const SEEN: f32 = 0.025;
}

/// How highlighter shows in the colour behind a word.
pub(crate) mod highlight {
    /// The words nearest to one, whose paper it is held against.
    pub(crate) const NEIGHBOURS: usize = 150;
    /// How much a step down counts against a step across.
    pub(crate) const DOWN: f32 = 2.0;
    /// Red against green counts this much more than red against blue.
    pub(crate) const GREEN_WEIGHT: f32 = 1.5;
    pub(crate) const EVEN: f32 = 0.11;
    pub(crate) const GAIN: f32 = 30.0;
    pub(crate) const LIMIT: f32 = 2.0;
    pub(crate) const UNSEEN: f32 = -0.5;
    /// A word whose print is this much more coloured than the page's says
    /// nothing, unless the colour behind it differs beyond doubt.
    pub(crate) const COLOURED_PRINT: f32 = 0.12;
    pub(crate) const BEYOND_DOUBT: f32 = 0.25;
}

/// How the frames of a page have to agree.
pub(crate) mod agreement {
    /// Frames that have to show a highlight or a margin line, where there
    /// are as many.
    pub(crate) const FRAMES: usize = 2;
}

/// How upright strokes are found. Sizes are in letter heights.
pub(crate) mod upright {
    /// The rows of a line that its print covers, from the baseline.
    pub(crate) const PRINT_ROWS: [f32; 2] = [-1.75, 0.6];
    pub(crate) const FIRST_INSET: f32 = 0.45;
    pub(crate) const LAST_INSET: f32 = 0.25;
    /// In pixels, small enough to leave no hole.
    pub(crate) const MASK_STEP: f32 = 0.7;
    pub(crate) const SIDE: f32 = 0.28;
    /// In pixels.
    pub(crate) const NARROWEST_SIDE: f32 = 2.0;
    pub(crate) const ROWS: f32 = 0.4;
    pub(crate) const DARKEST_COUNTED: f32 = 0.6;
    pub(crate) const NOISE_GAIN: f32 = 4.0;
    pub(crate) const FAINTEST: f32 = 0.028;
    pub(crate) const REACH: f32 = 0.35;
    pub(crate) const LEAST_HEIGHT: f32 = 2.6;
    pub(crate) const FILL: f32 = 0.85;
    /// Columns that it may lean for each row.
    pub(crate) const LEAN: f32 = 0.35;
    pub(crate) const BEND_OF_HEIGHT: f32 = 0.05;
    pub(crate) const BEND: f32 = 0.15;
    /// Strokes of one picture that are looked at.
    pub(crate) const MOST: usize = 200;
}

/// What is looked for at the ends of an upright. Sizes are in letter heights.
pub(crate) mod ends {
    pub(crate) const PROBE_STEP: f32 = 0.12;
    pub(crate) const PROBE_ROWS: i16 = 6;
    pub(crate) const PROBE_COLUMNS: [i16; 2] = [2, 6];
    pub(crate) const STARTS: i16 = 5;
    pub(crate) const START_STEP: f32 = 0.15;
    pub(crate) const FROM: f32 = 0.25;
    pub(crate) const FAR: f32 = 6.0;
    pub(crate) const SIDE: f32 = 0.28;
    pub(crate) const WANDER: f32 = 0.75;
    pub(crate) const SEEN: f32 = 0.025;
    pub(crate) const BREAK: f32 = 0.6;
}

/// Which upright is a margin line or bracket. Sizes are in letter heights.
pub(crate) mod margin {
    pub(crate) const FIRST_INSET: f32 = 0.4;
    pub(crate) const LAST_INSET: f32 = 0.3;
    pub(crate) const PAST_ENDS: f32 = 0.35;
    pub(crate) const MIDDLE_OF_LETTERS: f32 = 0.5;
    /// How near and how far the print beside a stroke may be.
    pub(crate) const SIDE: [f32; 2] = [-0.1, 7.0];
    pub(crate) const BEHIND: f32 = 5.0;
    pub(crate) const NOWHERE: f32 = 99.0;
    pub(crate) const LEAN_GAIN: f32 = 1.2;
    pub(crate) const EQUAL: f32 = 1.2;
    pub(crate) const APART_LEAST: f32 = 1.0;
    pub(crate) const APART_MOST: f32 = 12.0;
    /// An end bar longer than this points away from the print.
    pub(crate) const AWAY_BAR: f32 = 2.5;
    pub(crate) const LONG_BAR: f32 = 3.0;
    /// Bars to both sides of one end.
    pub(crate) const CROSSED: f32 = 1.5;
    /// A stroke this near or this far has to be tall to be believed.
    pub(crate) const DOUBTFUL_APART: [f32; 2] = [0.3, 3.0];
    pub(crate) const SURE_HEIGHT: f32 = 5.0;
    /// Words may be missing between the first and the last beside a stroke:
    /// this many for each word, and some more.
    pub(crate) const HOLES: f32 = 1.5;
    pub(crate) const HOLES_MORE: f32 = 5.0;
}
