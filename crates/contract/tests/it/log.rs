use contract::{Batch, Entry, EntryId, KeptEntry, LogPage, RefusedEntry, TakenBatch, Timestamp};
use pinned::{A, B, pinned, read, uuid};

fn entry() -> (Entry, String) {
    let json = format!(
        r#"{{"id":"{A}","at":5,"offset_minutes":60,"kind":"skipped","about":[],"details":{{}}}}"#
    );
    (read(&json), json)
}

#[test]
fn a_taken_batch_names_what_was_not_saved_and_why() {
    let sent = format!(
        r#"[{{"id":"{B}","at":5,"offset_minutes":0,"kind":"sung","about":[],"details":{{}}}}]"#
    );
    let batch: Batch = read(&sent);
    let refused = batch.refused().iter().map(RefusedEntry::from).collect();

    let why = "unknown kind of entry `sung`";
    pinned(
        TakenBatch { refused },
        &format!(r#"{{"refused":[{{"id":"{B}","why":"{why}"}}]}}"#),
    );
    let id = EntryId::from_uuid(uuid(B));
    let why = why.to_owned();
    pinned(
        RefusedEntry { id, why },
        &format!(r#"{{"id":"{B}","why":"unknown kind of entry `sung`"}}"#),
    );
}

#[test]
fn a_part_of_the_log_has_one_shape_in_json() {
    let (entry, json) = entry();
    let received = Timestamp::from_millis(9);
    let page = LogPage {
        entries: vec![KeptEntry { entry, received }],
        skipped: 2,
        next: Some(3),
    };
    let entries = format!(r#"[{{"entry":{json},"received":9}}]"#);
    pinned(
        page,
        &format!(r#"{{"entries":{entries},"skipped":2,"next":3}}"#),
    );
    pinned(
        LogPage::default(),
        r#"{"entries":[],"skipped":0,"next":null}"#,
    );
}
