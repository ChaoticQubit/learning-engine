use std::time::Duration;

const MOST: Limits = Limits {
    side: 4096,
    length: Duration::from_secs(60 * 60),
    wait: Duration::from_secs(30),
    memory: 1 << 30,
    tracks: 32,
    frames: 1 << 20,
};

/// How often the memory of a running program is asked for.
pub(crate) const BETWEEN_LOOKS: Duration = Duration::from_millis(10);

/// A program that runs and cannot be asked for this long is not left to run.
pub(crate) const MOST_UNSEEN: Duration = Duration::from_secs(1);

/// The largest block `ffprobe` may ask for. It only has to say what the file
/// holds, so the list of the frames of a track may fail to fit.
pub(crate) const MOST_BLOCK_OF_FFPROBE: u32 = 16 << 20;

/// The largest block `ffmpeg` may ask for: a picture of the longest side with
/// four bytes for each pixel, which half of this would not hold.
pub(crate) const MOST_BLOCK_OF_FFMPEG: u32 = 128 << 20;

/// What a video may ask of the machine. The default is the most: a larger value
/// counts as the default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The longest side of the video, in pixels.
    pub side: u32,
    pub length: Duration,
    /// How long to wait for the facts of a video and for each frame of it.
    pub wait: Duration,
    /// The bytes of memory one run of a program may hold.
    pub memory: u64,
    /// All tracks of the file: picture, sound and the notes a phone adds.
    pub tracks: u32,
    /// The frames of the picture track, where the file says how many.
    pub frames: u64,
}

impl Limits {
    pub(crate) fn no_larger_than_the_most(self) -> Self {
        Self {
            side: self.side.min(MOST.side),
            length: self.length.min(MOST.length),
            wait: self.wait.min(MOST.wait),
            memory: self.memory.min(MOST.memory),
            tracks: self.tracks.min(MOST.tracks),
            frames: self.frames.min(MOST.frames),
        }
    }
}

impl Default for Limits {
    fn default() -> Self {
        MOST
    }
}
