use contract::{AskedCards, CardAnswer, CardRefusal, Table};
use pinned::{pinned, read, refusal};

const CARD: &str = r#"{"measure":"time","splits":["day"],"period":{"first":"2026-01-01","last":"2026-01-31"},"filters":[]}"#;

#[test]
fn cards_are_asked_with_the_learner_s_clock() {
    let written = format!(r#"{{"offset_minutes":-420,"cards":[{CARD}]}}"#);
    let asked: AskedCards = read(&written);
    assert_eq!(
        (asked.offset_minutes.minutes(), asked.cards.len()),
        (-420, 1)
    );
    pinned(asked, &written);

    for wrong in [
        r#"{"cards":[]}"#,
        r#"{"offset_minutes":2000,"cards":[]}"#,
        r#"{"offset_minutes":0,"cards":[],"today":"2026-01-01"}"#,
    ] {
        assert!(!refusal::<AskedCards>(wrong).is_empty(), "{wrong}");
    }
}

#[test]
fn an_answer_is_a_table_or_the_name_of_why_there_is_none() {
    let table = Table::new(Vec::new(), Vec::new()).expect("a table");
    pinned(
        CardAnswer::Table(table),
        r#"{"table":{"columns":[],"rows":[],"found":0}}"#,
    );
    pinned(
        CardAnswer::Refused(CardRefusal::TooManyCards),
        r#"{"refused":"too-many-cards"}"#,
    );
    let newer: CardAnswer = read(r#"{"refused":"too-dull"}"#);
    assert_eq!(newer, CardAnswer::Refused(CardRefusal::Unknown));
}
