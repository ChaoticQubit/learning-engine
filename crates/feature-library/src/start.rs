use gateway_pdf::{Spot, Word};

/// The character of a page at which what starts at `spot` begins: that of the
/// first word of the topmost line under it. Without a height it is 0, and
/// under every word it is the end of the last one.
pub fn character_at(words: &[Word], spot: Option<Spot>) -> u32 {
    let Some((spot, down)) = spot.and_then(|spot| Some((spot, spot.down()?))) else {
        return 0;
    };
    let under = |word: &&Word| word.place.bottom() > down;
    let beside = |word: &&Word| spot.across().is_none_or(|edge| word.place.right() > edge);
    let in_column = words.iter().filter(under).filter(beside);
    let found = first_of_top_line(in_column.collect())
        .or_else(|| first_of_top_line(words.iter().filter(under).collect()));
    let end = words.last().map_or(0, |word| word.range.end());
    found.unwrap_or(end)
}

fn first_of_top_line(words: Vec<&Word>) -> Option<u32> {
    let top = words
        .iter()
        .min_by(|a, b| a.place.top().total_cmp(&b.place.top()))?;
    let line = words
        .iter()
        .filter(|word| word.place.top() < top.place.bottom());
    line.map(|word| word.range.start()).min()
}
