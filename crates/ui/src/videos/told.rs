use contract::{VideoProgress, VideoState, VideoStep};

/// What the learner reads of where their video is.
pub fn step_words(video: &VideoProgress) -> String {
    let words = match (video.state, video.step) {
        (VideoState::Waiting, _) => "Waiting for its turn",
        (VideoState::Stopped, _) => "Stopped",
        (VideoState::Failed, _) => "This video could not be read",
        (VideoState::Done, _) => "Your video is read",
        (VideoState::Reading, Some(VideoStep::ReadingStills)) => {
            return format!("Reading page {}", video.pages_found.max(1));
        }
        (VideoState::Reading, Some(VideoStep::FindingMarks)) => "Looking for your marks",
        (VideoState::Reading, _) => "Looking through your video",
    };
    words.to_owned()
}

/// How many pages and marks are found so far.
fn counted(many: u32, what: &str) -> String {
    let s = if many == 1 { "" } else { "s" };
    format!("{many} {what}{s}")
}

pub fn found_words(video: &VideoProgress) -> String {
    let pages = counted(video.pages_found, "page");
    let marks = counted(video.marks, "mark");
    format!("{pages} and {marks} found so far")
}
