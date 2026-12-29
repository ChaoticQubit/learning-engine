use gateway_pdf::{PageWords, Spot, Word};

/// How far under its spot, in heights of the page, a heading is looked for.
const REACH: f64 = 0.1;
/// The most letters and digits of a title that are compared.
const COMPARED: usize = 16;

/// The character of a page at which what starts at `spot` begins. That is where
/// the title stands just under the spot, and else the first word of the topmost
/// line under it. Without a height it is 0, and under every word it is the end
/// of the last one.
pub fn character_at(page: &PageWords, title: &str, spot: Option<Spot>) -> u32 {
    let Some((spot, down)) = spot.and_then(|spot| Some((spot, spot.down()?))) else {
        return 0;
    };
    let words = page.words();
    let under = |word: &Word| word.place.bottom() > down;
    let beside = |word: &Word| spot.across().is_none_or(|edge| word.place.right() > edge);
    let in_column: Vec<&Word> = words.iter().filter(|w| under(w) && beside(w)).collect();
    let found = heading(page, title, &in_column, down)
        .or_else(|| first_of_top_line(&in_column))
        .or_else(|| {
            let below: Vec<&Word> = words.iter().filter(|w| under(w)).collect();
            first_of_top_line(&below)
        });
    let end = words.last().map_or(0, |word| word.range.end());
    found.unwrap_or(end)
}

/// The highest of the words near the spot from which on the page reads as the
/// title does, with or without a leading `Chapter 2` and the like.
fn heading(page: &PageWords, title: &str, among: &[&Word], down: f64) -> Option<u32> {
    let mut parts = title.split_whitespace();
    let numbered = matches!(
        parts.next()?.to_lowercase().as_str(),
        "chapter" | "part" | "appendix"
    );
    let rest: String = parts.skip(1).collect();
    let wanted: Vec<String> = [Some(plain(title)), numbered.then(|| plain(&rest))]
        .into_iter()
        .flatten()
        .filter(|wanted| wanted.chars().count() > 2)
        .collect();
    let near = among.iter().filter(|word| word.place.top() < down + REACH);
    let reads_so = near.filter(|word| {
        let here = read_from(page, word);
        wanted.iter().any(|wanted| here.starts_with(wanted))
    });
    let highest = reads_so.min_by(|a, b| a.place.top().total_cmp(&b.place.top()))?;
    Some(highest.range.start())
}

/// The letters and digits of the page from `word` on.
fn read_from(page: &PageWords, word: &Word) -> String {
    let words = page.words();
    let from = words.partition_point(|other| other.range.start() < word.range.start());
    let mut read = String::new();
    for word in &words[from..] {
        read.push_str(&plain(page.word_text(word).unwrap_or_default()));
        if read.chars().count() >= COMPARED {
            break;
        }
    }
    read
}

/// Small letters and digits alone, no more than are compared.
fn plain(text: &str) -> String {
    let kept = text.chars().filter(|letter| letter.is_alphanumeric());
    kept.flat_map(char::to_lowercase).take(COMPARED).collect()
}

fn first_of_top_line(words: &[&Word]) -> Option<u32> {
    let top = words
        .iter()
        .min_by(|a, b| a.place.top().total_cmp(&b.place.top()))?;
    let line = words
        .iter()
        .filter(|word| word.place.top() < top.place.bottom());
    line.map(|word| word.range.start()).min()
}
