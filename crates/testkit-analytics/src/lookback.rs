use contract::{Cell, Filter, Label, Period, Timestamp};
use gateway_analytics::Fact;

use testkit_shared::cases;

use crate::asking::{
    DAY, NOON, ask, card, days, hold, label, made, measure, mine, number, take, topic,
};
use crate::run::{Case, Engine, Outcome};

pub(crate) fn cases() -> Vec<Case> {
    cases![
        a_question_known_before_the_period_and_forgotten_in_it_counts,
        a_filter_never_hides_the_answer_that_makes_a_lapse,
        answers_about_no_question_make_no_lapse,
        a_run_of_days_is_not_cut_at_the_start_of_the_period,
    ]
}

/// An answer about question 1, `days` from noon of 2024-02-29.
fn answer(number: u128, days: i64, practice: &str, result: &str) -> Fact {
    made(number, |parts| {
        parts.at = Timestamp::from_millis(NOON + days * DAY);
        parts.practice = label(practice);
        parts.about = vec![topic("book", 1), topic("question", 1)];
        parts.labels.insert(label("result"), label(result));
    })
}

/// The rows of one card of a measure.
async fn rows(
    engine: &Engine,
    id: &str,
    splits: &[Label],
    period: Period,
    filters: &[Filter],
) -> Result<Vec<Vec<Cell>>, String> {
    let measure = measure(engine, id)?;
    let asked = card(&measure, splits, period, filters)?;
    let got = ask(engine, mine(), &[asked]).await?;
    let table = got.into_iter().next().and_then(Result::ok);
    let table = table.ok_or_else(|| format!("{id} was not answered"))?;
    Ok(table.rows().to_vec())
}

async fn figure(
    engine: &Engine,
    id: &str,
    period: Period,
    filters: &[Filter],
) -> Result<Option<i64>, String> {
    let rows = rows(engine, id, &[], period, filters).await?;
    let cell = rows.first().and_then(|row| row.first());
    Ok(number(cell))
}

fn pressed(split: &str, value: &str) -> Filter {
    Filter::new(label(split), Cell::Label(label(value)))
}

async fn a_question_known_before_the_period_and_forgotten_in_it_counts(
    [engine, _]: [Engine; 2],
) -> Outcome {
    let known = answer(1, -19, "due", "right");
    take(&engine, &[known, answer(2, 0, "due", "wrong")]).await?;
    let period = days((2, 29), (3, 31));
    let lapses = figure(&engine, "lapses", period, &[]).await?;
    hold(lapses == Some(1), &format!("{lapses:?} lapses, not 1"))?;
    let asked = figure(&engine, "questions", period, &[]).await?;
    hold(
        asked == Some(1),
        &format!("{asked:?} questions in the period, not 1"),
    )?;
    let after = figure(&engine, "lapses", days((3, 1), (3, 31)), &[]).await?;
    hold(after.is_none(), "a lapse outside the period counts")
}

async fn a_filter_never_hides_the_answer_that_makes_a_lapse([engine, _]: [Engine; 2]) -> Outcome {
    let known = answer(1, 0, "due", "right");
    take(&engine, &[known, answer(2, 1, "picked", "wrong")]).await?;
    let period = days((2, 29), (3, 31));
    for filter in [pressed("result", "wrong"), pressed("practice", "picked")] {
        let lapses = figure(&engine, "lapses", period, std::slice::from_ref(&filter)).await?;
        hold(lapses == Some(1), &format!("{filter:?} hides the lapse"))?;
    }
    let by_practice = rows(&engine, "lapses", &[label("practice")], period, &[]).await?;
    let want = vec![vec![Cell::Label(label("picked")), Cell::Number(1)]];
    hold(
        by_practice == want,
        &format!("by practice: {by_practice:?}"),
    )
}

async fn answers_about_no_question_make_no_lapse([engine, _]: [Engine; 2]) -> Outcome {
    let of_a_book = |number, result| {
        made(number, |parts| {
            parts.about = vec![topic("book", number)];
            parts.labels.insert(label("result"), label(result));
        })
    };
    take(&engine, &[of_a_book(1, "right"), of_a_book(2, "wrong")]).await?;
    let lapses = figure(&engine, "lapses", days((2, 29), (3, 31)), &[]).await?;
    hold(
        lapses.unwrap_or(0) == 0,
        &format!("{lapses:?} lapses of no question"),
    )
}

/// Answers on the four days up to 1 March, the first two due, then picked.
async fn a_run_of_days_is_not_cut_at_the_start_of_the_period([engine, _]: [Engine; 2]) -> Outcome {
    let facts = [
        answer(1, -2, "due", "right"),
        answer(2, -1, "due", "right"),
        answer(3, 0, "picked", "right"),
        answer(4, 1, "picked", "right"),
    ];
    take(&engine, &facts).await?;
    let picked = [pressed("practice", "picked")];
    for (period, filters, want) in [
        (days((3, 1), (3, 1)), &[][..], Some(4)),
        (days((3, 2), (3, 2)), &[], Some(4)),
        (days((3, 1), (3, 31)), &picked, Some(0)),
        (days((3, 1), (3, 1)), &picked, Some(2)),
        (days((3, 20), (3, 25)), &[], None),
    ] {
        let run = figure(&engine, "days-in-a-row", period, filters).await?;
        let why = format!("{run:?} days in a row in {period:?} with {filters:?}");
        hold(run == want, &why)?;
    }
    let asked = figure(&engine, "questions", days((3, 1), (3, 1)), &[]).await?;
    hold(asked == Some(1), "an earlier answer counts as a question")
}
