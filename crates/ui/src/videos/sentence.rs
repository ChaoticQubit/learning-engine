use contract::CharRange;

/// The most characters shown before and after the marked words.
const AROUND: usize = 140;

/// A stretch of a sentence, marked by the learner or not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    pub text: String,
    pub marked: bool,
}

/// The marked words in their sentence. `ranges` count characters of the page
/// text and are in page order.
pub fn in_its_sentence(text: &str, ranges: &[CharRange]) -> Vec<Piece> {
    let page: Vec<char> = text.chars().map(spaced).collect();
    let marked: Vec<(usize, usize)> = ranges
        .iter()
        .map(|range| (range.start() as usize, range.end() as usize))
        .map(|(start, end)| (start.min(page.len()), end.min(page.len())))
        .collect();
    let (Some(&(first, _)), Some(&(_, last))) = (marked.first(), marked.last()) else {
        return Vec::new();
    };
    let (start, lead) = head(&page, first);
    let (end, trail) = tail(&page, last);
    let piece = |from: usize, to: usize, marked| Piece {
        text: page[from..to].iter().collect(),
        marked,
    };
    let mut pieces = Vec::new();
    let mut at = start;
    for (from, to) in marked {
        pieces.push(piece(at, from.max(at), false));
        pieces.push(piece(from, to, true));
        at = to;
    }
    pieces.push(piece(at, end.max(at), false));
    if let Some(one) = pieces.first_mut() {
        one.text.insert_str(0, lead);
    }
    if let Some(one) = pieces.last_mut() {
        one.text.push_str(trail);
    }
    pieces.retain(|one| !one.text.is_empty());
    pieces
}

fn spaced(letter: char) -> char {
    if letter.is_whitespace() { ' ' } else { letter }
}

fn ends(page: &[char], at: usize) -> bool {
    let stop = matches!(page.get(at), Some('.' | '!' | '?'));
    stop && page.get(at + 1).is_none_or(|next| *next == ' ')
}

/// Where the shown text begins, and what says that it was cut there.
fn head(page: &[char], first: usize) -> (usize, &'static str) {
    let after = (0..first).rev().find(|&at| ends(page, at));
    let mut start = after.map_or(0, |at| at + 1);
    while start < first && page[start] == ' ' {
        start += 1;
    }
    if first - start <= AROUND {
        return (start, "");
    }
    let near = first - AROUND;
    let space = (near..first).find(|&at| page[at] == ' ');
    (space.map_or(near, |at| at + 1), "… ")
}

fn tail(page: &[char], last: usize) -> (usize, &'static str) {
    let stop = (last.saturating_sub(1)..page.len()).find(|&at| ends(page, at));
    let end = stop.map_or(page.len(), |at| at + 1);
    if end - last <= AROUND {
        return (end, "");
    }
    let near = last + AROUND;
    let space = (last..near).rev().find(|&at| page[at] == ' ');
    (space.unwrap_or(near), " …")
}
