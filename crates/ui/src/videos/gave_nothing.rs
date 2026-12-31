use contract::{PageState, VideoPage};

/// Why parts of a video gave no mark, one line for each reason.
pub fn gave_nothing(pages: &[VideoPage]) -> Vec<String> {
    let reasons = [
        (
            PageState::TooFewFrames,
            "moment",
            "was too blurred",
            "were too blurred",
        ),
        (
            PageState::NotReadable,
            "moment",
            "could not be read",
            "could not be read",
        ),
        (
            PageState::SeveralPages,
            "moment",
            "showed more than one page",
            "showed more than one page",
        ),
        (PageState::NoMarks, "page", "had no mark", "had no mark"),
    ];
    let line = |(state, what, one, more): (PageState, &str, &str, &str)| match pages
        .iter()
        .filter(|page| page.state == state)
        .count()
    {
        0 => None,
        1 => Some(format!("1 {what} {one}")),
        many => Some(format!("{many} {what}s {more}")),
    };
    reasons.into_iter().filter_map(line).collect()
}
