/// The plain hyphen, the one of its own and the one shown only at a line end.
const HYPHENS: [char; 3] = ['-', '\u{2010}', '\u{ad}'];

/// Data between lines the data does not hold, so that none of it can close its
/// own marks. Each part is named by what follows the mark; an empty one is
/// left out. Gives the mark and the text.
pub(crate) fn fenced(parts: &[(&str, &str)]) -> (String, String) {
    let all: Vec<&str> = parts.iter().map(|(_, text)| *text).collect();
    let mark = mark_not_in(&all.join("\n"));
    let filled = parts.iter().filter(|(_, text)| !text.is_empty());
    let blocks = filled.map(|(name, text)| format!("<<<{mark}{name}\n{text}\n{mark}{name}>>>"));
    let blocks: Vec<String> = blocks.collect();
    let input = blocks.join("\n");
    (mark, input)
}

/// The passage without its line breaks, which a model copies badly: it glues
/// the words on both sides. A word broken by a hyphen is joined at the hyphen.
pub(crate) fn running(passage: &str) -> String {
    let mut running = String::new();
    for line in passage.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        if !running.is_empty() && !words.is_empty() && !breaks_a_word(&running) {
            running.push(' ');
        }
        running.push_str(&words.join(" "));
    }
    running
}

fn breaks_a_word(line: &str) -> bool {
    let before = line.strip_suffix(HYPHENS);
    before.is_some_and(|before| before.ends_with(char::is_alphabetic))
}

fn mark_not_in(data: &str) -> String {
    let mut mark = String::from("PAGE");
    while data.contains(&mark) {
        mark.push('X');
    }
    mark
}
