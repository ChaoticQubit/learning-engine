use crate::study::result::Tone;

const LINES: [&str; 5] = [
    "Take your time. I have grass.",
    "I know this one. I will not help.",
    "Slowly. The hill is not going anywhere.",
    "Quick one.",
    "I am listening. With both ears.",
];

/// What Wick says beside question `at` of `total`, counted from 0.
pub fn asking_line(at: usize, total: usize) -> &'static str {
    if total > 1 && at + 1 == total {
        "Last one. Then we both lie down."
    } else {
        LINES[at % LINES.len()]
    }
}

/// What Wick says of the mark.
pub fn marked_line(tone: Tone) -> &'static str {
    match tone {
        Tone::Right => "Lit. I felt that one.",
        Tone::Partly => "Half lit. We come back.",
        Tone::Wrong => "Dark for now. We come back.",
    }
}
