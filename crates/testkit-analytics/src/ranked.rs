use std::cmp::Reverse;

use contract::{Cell, Label, MOST_ROWS, Measure, RowCount, Table, Top};
use gateway_analytics::{CardRefused, Fact};

use testkit_shared::cases;

use crate::asking::{
    DAY, NOON, ask, card, hold, label, made, measure, mine, number, sample, take, topic, whole,
};
use crate::run::{Case, Engine, Outcome};

pub(crate) fn cases() -> Vec<Case> {
    cases![
        the_top_rows_are_the_largest_of_all_ties_as_in_the_whole_table,
        the_last_rows_are_those_with_the_newest_fact,
        a_table_too_long_whole_still_has_top_rows,
    ]
}

/// An answer about a question, `days` from noon of 2024-02-29, that took
/// `seconds`.
fn timed(number: u128, question: u128, days: i64, seconds: i64) -> Fact {
    made(number, |parts| {
        parts.at = contract::Timestamp::from_millis(NOON + days * DAY);
        parts.about = vec![topic("book", 1), topic("question", question)];
        parts.numbers.insert(label("active-ms"), seconds * 1000);
    })
}

/// Questions whose times tie and whose newest answers are in no order of ids,
/// two of them at the same moment.
fn uneven() -> Vec<Fact> {
    vec![
        timed(11, 1, 3, 10),
        timed(12, 2, 0, 30),
        timed(13, 3, 4, 10),
        timed(14, 4, 1, 30),
        timed(15, 5, 2, 20),
        timed(16, 2, -1, 5),
        timed(17, 6, 2, 5),
    ]
}

fn count(rows: usize) -> Result<RowCount, String> {
    RowCount::new(rows).map_err(|error| error.to_string())
}

async fn one(
    engine: &Engine,
    measure: &Measure,
    splits: &[Label],
    top: Option<Top>,
) -> Result<Result<Table, CardRefused>, String> {
    let mut asked = card(measure, splits, whole(), &[])?;
    if let Some(top) = top {
        asked = asked.with_top(top);
    }
    let mut got = ask(engine, mine(), &[asked]).await?;
    got.pop().ok_or_else(|| "no answer".to_owned())
}

async fn table(
    engine: &Engine,
    measure: &Measure,
    splits: &[Label],
    top: Option<Top>,
) -> Result<Table, String> {
    let got = one(engine, measure, splits, top).await?;
    got.map_err(|why| format!("{} was refused: {why}", measure.id.as_str()))
}

fn value(row: &[Cell], splits: usize) -> Option<i64> {
    number(row.get(splits))
}

async fn the_top_rows_are_the_largest_of_all_ties_as_in_the_whole_table(
    [engine, _]: [Engine; 2],
) -> Outcome {
    take(&engine, &uneven()).await?;
    take(&engine, &sample()).await?;
    for measure in engine.catalogue() {
        for split in &measure.splits {
            let splits = std::slice::from_ref(split);
            let all = table(&engine, &measure, splits, None).await?;
            let mut ranked = all.rows().to_vec();
            ranked.sort_by_key(|row| Reverse(value(row, 1)));
            for rows in [1, 3, MOST_ROWS] {
                let top = Some(Top::Most(count(rows)?));
                let got = table(&engine, &measure, splits, top).await?;
                let want = &ranked[..rows.min(ranked.len())];
                let fair = got.rows() == want && got.found() == ranked.len();
                hold(fair, &format!("the top {rows} of {ranked:?} gave {got:?}"))?;
            }
        }
    }
    Ok(())
}

async fn the_last_rows_are_those_with_the_newest_fact([engine, _]: [Engine; 2]) -> Outcome {
    take(&engine, &uneven()).await?;
    let questions = measure(&engine, "questions")?;
    let top = Some(Top::Last(count(4)?));
    let got = table(&engine, &questions, &[label("question")], top).await?;
    let named = |row: &Vec<Cell>| row.first().cloned();
    let newest: Vec<_> = got.rows().iter().filter_map(named).collect();
    let want = [3, 1, 5, 6].map(|number| Cell::Topic(topic("question", number)));
    hold(
        newest == want && got.found() == 6,
        &format!("expected {want:?} of 6, got {got:?}"),
    )
}

async fn a_table_too_long_whole_still_has_top_rows([engine, _]: [Engine; 2]) -> Outcome {
    let many = MOST_ROWS as u128 + 1;
    let facts: Vec<_> = (1..=many)
        .map(|number| timed(number, number, 0, 1))
        .collect();
    take(&engine, &facts).await?;
    let questions = measure(&engine, "questions")?;
    let split = [label("question")];
    let whole_table = one(&engine, &questions, &split, None).await?;
    hold(
        whole_table == Err(CardRefused::TooManyRows),
        "a table of too many rows was not refused",
    )?;
    for top in [Top::Most(count(2)?), Top::Last(count(2)?)] {
        let got = table(&engine, &questions, &split, Some(top)).await?;
        let fair = got.rows().len() == 2 && got.found() == MOST_ROWS + 1;
        hold(fair, &format!("{top:?} gave {got:?}"))?;
    }
    Ok(())
}
