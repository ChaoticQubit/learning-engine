use contract::{Card, Measure};

use crate::{CardRefused, MOST_CARDS};

/// The measure that answers the card at `place` of one call, or why the card
/// is refused. Every engine refuses by these rules.
pub fn measure_for<'a>(
    catalogue: &'a [Measure],
    place: usize,
    card: &Card,
) -> Result<&'a Measure, CardRefused> {
    if place >= MOST_CARDS {
        return Err(CardRefused::TooManyCards);
    }
    let measure = catalogue
        .iter()
        .find(|measure| measure.id == *card.measure())
        .ok_or(CardRefused::UnknownMeasure)?;
    let splits = card.splits();
    if !splits.iter().all(|split| measure.splits.contains(split)) {
        return Err(CardRefused::UnknownSplit);
    }
    let repeats = |(at, split)| splits.iter().skip(at + 1).any(|other| other == split);
    if splits.iter().enumerate().any(repeats) {
        return Err(CardRefused::RepeatedSplit);
    }
    Ok(measure)
}
