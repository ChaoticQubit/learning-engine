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

/// How many pages and marks are found so far, once there is one to tell of.
pub fn found_words(video: &VideoProgress) -> Option<String> {
    let pages = (video.pages_found > 0).then(|| counted(video.pages_found, "page"))?;
    let marks = match video.marks {
        0 => String::new(),
        many => format!(", {}", counted(many, "mark")),
    };
    Some(format!("{pages}{marks} found"))
}

/// How much of the step is done, out of how much, where both are known.
pub fn share(video: &VideoProgress) -> Option<(u32, u32)> {
    let (done, all) = match (video.state, video.step) {
        (VideoState::Reading, Some(VideoStep::ReadingStills)) => (video.stills_read, video.stills),
        (VideoState::Reading, Some(VideoStep::FindingMarks)) => {
            (video.pages_done, video.pages_found)
        }
        _ => return None,
    };
    (all > 0).then_some((done.min(all), all))
}

pub(crate) fn counted(many: u32, what: &str) -> String {
    let s = if many == 1 { "" } else { "s" };
    format!("{many} {what}{s}")
}
