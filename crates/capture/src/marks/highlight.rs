use super::measure::Measure;
use super::numbers::highlight as number;
use super::quantile::median;
use super::reading::{PageSpan, Point, ReadLine};
use super::runs::runs;
use super::words::{Run, Words};

/// A measured word with its middle on the frame.
struct Placed<'a> {
    at: Point,
    measure: &'a Measure,
    page_words: Option<PageSpan>,
}

/// The highlighted runs that one frame shows.
pub(crate) fn highlights(lines: &[ReadLine], measures: &[Measure], count: u32) -> Vec<Run> {
    let words: Vec<Placed<'_>> = measures.iter().filter_map(|m| place(lines, m)).collect();
    let print = median(measures.iter().map(|m| m.colours.print[0]).collect()).unwrap_or(0.0);
    let mut said = vec![number::UNSEEN; count as usize];
    for word in &words {
        let Some(span) = word.page_words else {
            continue;
        };
        let apart = apart(&words, word);
        let plain = word.measure.colours.print[0] - print > -number::COLOURED_PRINT
            || apart > number::BEYOND_DOUBT;
        let speaks = (apart - number::EVEN) * number::GAIN;
        let says = if plain {
            speaks.clamp(-number::LIMIT, number::LIMIT)
        } else {
            -number::LIMIT
        };
        for page_word in span.words() {
            said[page_word as usize] = says;
        }
    }
    let onward = vec![0.0; said.len()];
    runs(&said, &onward)
        .into_iter()
        .map(|run| {
            let mean = said[run.clone()].iter().sum::<f32>() / run.len() as f32;
            let sure = (mean / number::LIMIT).clamp(0.0, 1.0);
            (
                Words(std::iter::once(run.start as u32..run.end as u32).collect()),
                sure,
            )
        })
        .collect()
}

fn place<'a>(lines: &[ReadLine], measure: &'a Measure) -> Option<Placed<'a>> {
    let (line, word) = measure.place;
    let word = lines.get(line)?.words.get(word)?;
    let at = std::array::from_fn(|k| word.corners.iter().map(|c| c[k]).sum::<f32>() / 4.0);
    Some(Placed {
        at,
        measure,
        page_words: word.page_words,
    })
}

/// How far the colour behind a word is from the usual one around it.
fn apart(words: &[Placed<'_>], of: &Placed<'_>) -> f32 {
    let distance = |other: &Placed<'_>| {
        (other.at[0] - of.at[0]).abs() + number::DOWN * (other.at[1] - of.at[1]).abs()
    };
    let mut near: Vec<(f32, [f32; 2])> = words
        .iter()
        .map(|w| (distance(w), w.measure.colours.tint))
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.truncate(number::NEIGHBOURS);
    let from_usual = |k: usize| {
        let usual = median(near.iter().map(|x| x.1[k]).collect()).unwrap_or(0.0);
        (of.measure.colours.tint[k] - usual).abs()
    };
    from_usual(0).max(from_usual(1) * number::GREEN_WEIGHT)
}
