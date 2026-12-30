use crate::study::result::Tone;
use crate::study::walk::counted;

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
        Tone::Guessed => "Lucky step. We come back.",
    }
}

/// What Wick says at the end, of the `lit` lamps of `total`.
pub fn done_line(lit: usize, total: usize) -> String {
    match lit {
        _ if total == 0 => "Nothing to walk just now.".to_owned(),
        0 => "Dark, all of it. It happens to good goats.".to_owned(),
        lit if lit == total => "All of them. I am going to lie down now.".to_owned(),
        lit => format!("{} lit. The rest we get next time.", counted(lit)),
    }
}
