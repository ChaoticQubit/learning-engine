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
