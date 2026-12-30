use contract::{
    Batch, Detail, Details, Entry, EntryError, EntryId, EntryKind, EntryParts, Label,
    MOST_DETAIL_BYTES, MOST_ENTRIES, MOST_TOPICS, OffsetError, Timestamp, Topic, UtcOffset,
};
use pinned::{A, B, pinned, read, refusal, uuid};

fn label(name: &str) -> Label {
    Label::new(name).expect("a label")
}

fn utc(minutes: i16) -> UtcOffset {
    UtcOffset::new(minutes).expect("a fair offset")
}

fn topic() -> Topic {
    Topic {
        kind: label("book"),
        id: uuid(B),
    }
}

fn details(pairs: &[(&str, Detail)]) -> Result<Details, EntryError> {
    let pairs = pairs.iter().map(|(key, value)| (label(key), value.clone()));
    Details::new(pairs.collect())
}

fn made(about: Vec<Topic>) -> Result<Entry, EntryError> {
    Entry::new(EntryParts {
        id: EntryId::from_uuid(uuid(A)),
        at: Timestamp::from_millis(5),
        offset_minutes: utc(0),
        kind: EntryKind::Answered,
        about,
        details: Details::default(),
    })
}

fn json(kind: &str, offset: i32, about: &str, more: &str) -> String {
    format!(
        r#"{{"id":"{A}","at":5,"offset_minutes":{offset},"kind":"{kind}","about":{about},"details":{{{more}}}}}"#
    )
}

/// Why the one refused entry of `batch`, which has the id [`B`], was refused.
fn only_refused(batch: &Batch) -> EntryError {
    let [refused] = batch.refused() else {
        panic!("one refusal, got {:?}", batch.refused());
    };
    assert_eq!(refused.id, EntryId::from_uuid(uuid(B)));
    refused.why.clone()
}

#[test]
fn an_entry_has_one_shape_in_json() {
    let id = EntryId::from_uuid(uuid(A));
    let held = details(&[
        ("guess", Detail::Flag(true)),
        ("active-ms", Detail::Number(-3)),
        ("mode", Detail::Text("due".to_owned())),
    ]);
    let entry = Entry::new(EntryParts {
        id,
        at: Timestamp::from_millis(5),
        offset_minutes: utc(-420),
        kind: EntryKind::AnswerPicked,
        about: vec![topic()],
        details: held.unwrap(),
    });
    let more = r#""active-ms":-3,"guess":true,"mode":"due""#;
    let about = format!(r#"[{{"kind":"book","id":"{B}"}}]"#);
    pinned(entry.unwrap(), &json("answer-picked", -420, &about, more));
}

#[test]
fn every_kind_has_the_name_it_is_written_with() {
    for kind in EntryKind::ALL {
        let name = kind.as_str();
        pinned(*kind, &format!("\"{name}\""));
        assert_eq!(EntryKind::from_name(name), Some(*kind));
    }
    assert_eq!(EntryKind::ALL.len(), 18);
    let resumed = EntryKind::from_name("focus-resumed");
    assert_eq!(resumed, Some(EntryKind::FocusResumed));
    assert_eq!(EntryKind::from_name("danced"), None);
}

#[test]
fn a_distance_from_utc_that_no_place_has_is_refused() {
    let message = refusal::<Entry>(&json("answered", 900, "[]", ""));
    let why = EntryError::Offset(OffsetError::TooFar).to_string();
    assert!(message.contains(&why), "{message}");
}

#[test]
fn too_many_topics_are_refused() {
    assert!(made(vec![topic(); MOST_TOPICS]).is_ok());
    let over = made(vec![topic(); MOST_TOPICS + 1]);
    assert_eq!(over, Err(EntryError::TooManyTopics));
}

#[test]
fn details_over_their_size_are_refused() {
    let text = |length| Detail::Text("x".repeat(length));
    assert!(details(&[("k", text(MOST_DETAIL_BYTES - 1))]).is_ok());
    let over = details(&[("k", text(MOST_DETAIL_BYTES))]);
    assert_eq!(over, Err(EntryError::DetailsTooLarge));
    let many =
        (0..MOST_DETAIL_BYTES).map(|number| (label(&format!("k{number}")), Detail::Flag(true)));
    assert_eq!(
        Details::new(many.collect()),
        Err(EntryError::DetailsTooLarge)
    );
    let long = format!(r#""k":"{}""#, "x".repeat(MOST_DETAIL_BYTES));
    refusal::<Entry>(&json("answered", 0, "[]", &long));
}

#[test]
fn details_hold_only_plain_values() {
    for value in [r#"{"a":1}"#, "[1]", "null", "1.5"] {
        refusal::<Entry>(&json("answered", 0, "[]", &format!("\"k\":{value}")));
    }
}

#[test]
fn an_unknown_kind_is_refused_with_its_name() {
    let message = refusal::<Entry>(&json("danced", 0, "[]", ""));
    assert!(
        message.contains("unknown kind of entry `danced`"),
        "{message}"
    );
}

#[test]
fn one_wrong_entry_does_not_break_the_others_of_a_batch() {
    let good = json("skipped", 0, "[]", "");
    let new = json("danced", 0, "[]", "").replace(A, B);
    let batch: Batch = read(&format!("[{good},{new},{good}]"));
    assert_eq!(batch.entries().len(), 2);
    let why = EntryError::UnknownKind("danced".to_owned());
    assert_eq!(only_refused(&batch), why);
}

#[test]
fn an_entry_of_another_shape_does_not_break_the_others_of_a_batch() {
    let good = json("skipped", 0, "[]", "");
    let more = json("skipped", 0, "[]", "").replace("\"at\":5", "\"at\":5,\"new\":1");
    let others = [
        json("skipped", 0, "[]", r#""k":1.5"#),
        json("skipped", 0, "[]", r#""Not A Label":1"#),
        json("skipped", 40_000, "[]", ""),
        json("skipped", 0, r#"[{"kind":"planet"}]"#, ""),
        more,
    ];
    for other in others {
        let other = other.replace(A, B);
        let batch: Batch = read(&format!("[{good},{other},{good}]"));
        assert_eq!(batch.entries().len(), 2, "{other}");
        assert_eq!(only_refused(&batch), EntryError::Shape);
    }
    refusal::<Batch>(&format!(r#"[{good},{{"at":5}}]"#));
}

#[test]
fn a_long_unknown_name_is_cut_in_the_reason() {
    let message = refusal::<Entry>(&json(&"d".repeat(10_000), 0, "[]", ""));
    assert!(message.len() < 200, "{}", message.len());
}

#[test]
fn a_batch_over_its_size_is_refused_whole() {
    let list = |length| format!("[{}]", vec![json("skipped", 0, "[]", ""); length].join(","));
    let batch: Batch = read(&list(MOST_ENTRIES));
    assert_eq!(batch.entries().len(), MOST_ENTRIES);
    let message = refusal::<Batch>(&list(MOST_ENTRIES + 1));
    assert!(message.contains("batch"), "{message}");
}
