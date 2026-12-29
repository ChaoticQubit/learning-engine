use std::fmt;

/// Why a video gave no picture. No variant holds text from the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum VideoError {
    Damaged,
    /// The file has no video track.
    NoPicture,
    /// The video asks for more than a limit allows: a side, the length, the
    /// tracks, the frames or the memory to read it.
    TooLarge,
    TooSlow,
    /// The program that reads videos is not there.
    NoProgram,
    Failed,
}

impl fmt::Display for VideoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Damaged => "the video file is damaged or of a kind that is not read",
            Self::NoPicture => "the file holds no picture",
            Self::TooLarge => "the video is too large or too long",
            Self::TooSlow => "the video took too long to read",
            Self::NoProgram => "ffmpeg is not there to read the video",
            Self::Failed => "the video could not be read",
        })
    }
}

impl std::error::Error for VideoError {}
