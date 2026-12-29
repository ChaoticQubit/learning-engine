use std::collections::HashSet;
use std::fmt::Debug;

use contract::{
    AnswerId, BookId, CaptureId, CharRange, ConceptId, Event, EventKind, Feature, Grade,
    HighlightId, JobId, LearnerId, Memory, MemoryError, NoteId, Origin, PageIndex, PageState,
    QualityIssue, QuestionId, Quote, QuoteError, Rect, Scope, TenantId, Timestamp,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use uuid::Uuid;

const A: &str = "00000000-0000-0000-0000-00000000000a";
const B: &str = "00000000-0000-0000-0000-00000000000b";
const C: &str = "00000000-0000-0000-0000-00000000000c";
const D: &str = "00000000-0000-0000-0000-00000000000d";

fn uuid(text: &str) -> Uuid {
    Uuid::parse_str(text).expect("a valid uuid")
}

fn pinned<T>(value: T, json: &str)
where
    T: Serialize + DeserializeOwned + PartialEq + Debug,
{
    assert_eq!(serde_json::to_string(&value).expect("serializes"), json);
    assert_eq!(serde_json::from_str::<T>(json).expect("parses"), value);
}

fn refusal<T: DeserializeOwned + Debug>(json: &str) -> String {
    serde_json::from_str::<T>(json)
        .expect_err("must be refused")
        .to_string()
}

#[test]
fn every_id_is_a_plain_string() {
    let json = format!("\"{A}\"");
    pinned(TenantId::from_uuid(uuid(A)), &json);
    pinned(LearnerId::from_uuid(uuid(A)), &json);
    pinned(BookId::from_uuid(uuid(A)), &json);
    pinned(CaptureId::from_uuid(uuid(A)), &json);
    pinned(HighlightId::from_uuid(uuid(A)), &json);
    pinned(QuestionId::from_uuid(uuid(A)), &json);
    pinned(ConceptId::from_uuid(uuid(A)), &json);
    pinned(NoteId::from_uuid(uuid(A)), &json);
    pinned(JobId::from_uuid(uuid(A)), &json);
    pinned(AnswerId::from_uuid(uuid(A)), &json);
    assert!(refusal::<BookId>("\"not-a-uuid\"").contains("UUID"));
}

#[test]
fn ids_compare_hash_and_print_by_their_uuid() {
    let low = BookId::from_uuid(uuid(A));
    let high = BookId::from_uuid(uuid(B));
    let copy = low;
    assert_eq!(low, copy);
    assert!(low < high);
    assert_eq!(low.max(high), high);
    assert_eq!(HashSet::from([low, copy, high]).len(), 2);
    assert_eq!(format!("{low:?}"), format!("Id({A})"));
    assert_eq!(low.uuid(), uuid(A));
}

fn scope() -> Scope {
    Scope {
        tenant: TenantId::from_uuid(uuid(A)),
        learner: LearnerId::from_uuid(uuid(B)),
    }
}

fn scope_json() -> String {
    format!("{{\"tenant\":\"{A}\",\"learner\":\"{B}\"}}")
}

#[test]
fn scope_is_pinned() {
    pinned(scope(), &scope_json());
}

#[test]
fn quote_and_its_parts_are_pinned() {
    let page = PageIndex::new(0);
    let range = CharRange::new(3, 8).expect("valid range");
    let rect = Rect::new(0.0, 0.25, 0.5, 1.0).expect("valid rect");
    let quote = Quote {
        text: "hello".to_owned(),
        page,
        range,
        boxes: vec![rect],
    };
    let range_json = r#"{"start":3,"end":8}"#;
    let rect_json = r#"{"left":0.0,"top":0.25,"right":0.5,"bottom":1.0}"#;
    pinned(page, "0");
    pinned(range, range_json);
    pinned(rect, rect_json);
    pinned(
        quote,
        &format!(r#"{{"text":"hello","page":0,"range":{range_json},"boxes":[{rect_json}]}}"#),
    );
    assert_eq!(page.get(), 0);
    assert_eq!((range.start(), range.end()), (3, 8));
    assert_eq!(
        (rect.left(), rect.top(), rect.right(), rect.bottom()),
        (0.0, 0.25, 0.5, 1.0)
    );
}

#[test]
fn empty_or_reversed_ranges_cannot_be_built() {
    for (start, end) in [(0, 0), (5, 5), (8, 3), (u32::MAX, 0)] {
        let error = QuoteError::EmptyRange { start, end };
        assert_eq!(CharRange::new(start, end), Err(error));
        let json = format!(r#"{{"start":{start},"end":{end}}}"#);
        assert!(refusal::<CharRange>(&json).contains(&error.to_string()));
    }
    assert!(refusal::<CharRange>(r#"{"start":-1,"end":2}"#).contains("-1"));
}

#[test]
fn rects_off_the_page_or_without_area_cannot_be_built() {
    let cases = [
        ([-0.1, 0.0, 0.5, 0.5], QuoteError::OutsidePage),
        ([0.0, -0.1, 0.5, 0.5], QuoteError::OutsidePage),
        ([0.0, 0.0, 1.1, 0.5], QuoteError::OutsidePage),
        ([0.0, 0.0, 0.5, 1.1], QuoteError::OutsidePage),
        ([0.5, 0.0, 0.5, 0.5], QuoteError::NoWidth),
        ([0.6, 0.0, 0.5, 0.5], QuoteError::NoWidth),
        ([0.0, 0.5, 0.5, 0.5], QuoteError::NoHeight),
        ([0.0, 0.6, 0.5, 0.5], QuoteError::NoHeight),
    ];
    for ([left, top, right, bottom], error) in cases {
        assert_eq!(Rect::new(left, top, right, bottom), Err(error));
        let json = format!(r#"{{"left":{left},"top":{top},"right":{right},"bottom":{bottom}}}"#);
        assert!(refusal::<Rect>(&json).contains(&error.to_string()));
    }
}

#[test]
fn rects_with_edges_that_are_not_finite_cannot_be_built() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for edge in 0..4 {
            let mut edges = [0.0, 0.0, 1.0, 1.0];
            edges[edge] = bad;
            let [left, top, right, bottom] = edges;
            let built = Rect::new(left, top, right, bottom);
            assert_eq!(built, Err(QuoteError::NotFinite));
        }
    }
    for bad in ["1e999", "-1e999", "null", "\"NaN\""] {
        let json = format!(r#"{{"left":{bad},"top":0,"right":1,"bottom":1}}"#);
        refusal::<Rect>(&json);
    }
}

#[test]
fn a_quote_with_a_wrong_part_is_refused() {
    let json = r#"{"text":"a","page":0,"range":{"start":2,"end":1},"boxes":[]}"#;
    assert!(refusal::<Quote>(json).contains("start 2"));
    let json = r#"{"text":"a","page":-1,"range":{"start":0,"end":1},"boxes":[]}"#;
    assert!(refusal::<Quote>(json).contains("-1"));
}

#[test]
fn study_values_are_pinned() {
    pinned(Origin::Book, r#""book""#);
    pinned(Origin::CrossBook, r#""cross-book""#);
    pinned(Origin::UserNote, r#""user-note""#);
    pinned(Origin::BeyondBook, r#""beyond-book""#);
    pinned(Grade::Again, r#""again""#);
    pinned(Grade::Good, r#""good""#);
    pinned(Grade::Unsure, r#""unsure""#);
    pinned(QualityIssue::Blurred, r#""blurred""#);
    pinned(QualityIssue::Glare, r#""glare""#);
    pinned(QualityIssue::CutOff, r#""cut-off""#);
    pinned(QualityIssue::TooDark, r#""too-dark""#);
    pinned(PageState::Captured, r#""captured""#);
    pinned(
        PageState::LowQuality(QualityIssue::CutOff),
        r#"{"low-quality":"cut-off"}"#,
    );
    pinned(PageState::NotMatched, r#""not-matched""#);
    pinned(PageState::NoUsableFrame, r#""no-usable-frame""#);
}

#[test]
fn every_feature_is_written_as_its_name() {
    pinned(Feature::MindMap, r#""mind-map""#);
    for &feature in Feature::ALL {
        pinned(feature, &format!("\"{}\"", feature.name()));
    }
}

#[test]
fn all_lists_every_feature() {
    let message = refusal::<Feature>(r#""?""#);
    let (_, expected) = message.split_once("expected").expect("lists the variants");
    let known: Vec<&str> = expected.split('`').skip(1).step_by(2).collect();
    let listed: Vec<&str> = Feature::ALL.iter().map(|feature| feature.name()).collect();
    assert_eq!(known, listed);
}

#[test]
fn only_mind_map_needs_another_feature() {
    for feature in Feature::ALL {
        let needs: &[Feature] = match feature.name() {
            "mind-map" => &[Feature::Ideas],
            _ => &[],
        };
        assert_eq!(feature.needs(), needs, "{}", feature.name());
    }
}

#[test]
fn events_are_pinned() {
    let book = BookId::from_uuid(uuid(C));
    let added = EventKind::BookAdded { book };
    let confirmed = EventKind::HighlightConfirmed {
        book,
        highlight: HighlightId::from_uuid(uuid(D)),
    };
    let added_json = format!(r#"{{"book-added":{{"book":"{C}"}}}}"#);
    let confirmed_json = format!(r#"{{"highlight-confirmed":{{"book":"{C}","highlight":"{D}"}}}}"#);
    pinned(added.clone(), &added_json);
    pinned(confirmed, &confirmed_json);
    let event = Event {
        scope: scope(),
        kind: added,
    };
    let scope = scope_json();
    pinned(
        event,
        &format!(r#"{{"scope":{scope},"kind":{added_json}}}"#),
    );
}

#[test]
fn a_timestamp_is_a_plain_number_of_milliseconds() {
    for (millis, json) in [
        (0, "0"),
        (1_767_225_600_123, "1767225600123"),
        (-1, "-1"),
        (i64::MAX, "9223372036854775807"),
    ] {
        pinned(Timestamp::from_millis(millis), json);
        assert_eq!(Timestamp::from_millis(millis).as_millis(), millis);
    }
    assert!(Timestamp::from_millis(1) < Timestamp::from_millis(2));
    refusal::<Timestamp>("1.5");
    refusal::<Timestamp>("\"0\"");
}

#[test]
fn memory_is_pinned() {
    let due = Timestamp::from_millis(86_400_000);
    let memory = Memory::new(2.5, 5.0, due).expect("valid memory");
    pinned(
        memory,
        r#"{"stability":2.5,"difficulty":5.0,"due":86400000}"#,
    );
    assert_eq!(
        (memory.stability(), memory.difficulty(), memory.due()),
        (2.5, 5.0, due)
    );
}

#[test]
fn memory_needs_finite_values_above_zero() {
    let due = Timestamp::from_millis(0);
    for bad in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(Memory::new(bad, 1.0, due), Err(MemoryError::Stability));
        assert_eq!(Memory::new(1.0, bad, due), Err(MemoryError::Difficulty));
    }
}

#[test]
fn memory_with_a_wrong_value_is_refused_from_json() {
    for (field, error) in [
        ("stability", MemoryError::Stability),
        ("difficulty", MemoryError::Difficulty),
    ] {
        for bad in ["0", "-1"] {
            let json = memory_json(field, bad);
            assert!(refusal::<Memory>(&json).contains(&error.to_string()));
        }
        for bad in ["1e999", "-1e999", "null", "\"NaN\""] {
            refusal::<Memory>(&memory_json(field, bad));
        }
    }
}

fn memory_json(field: &str, value: &str) -> String {
    let good = r#"{"stability":1,"difficulty":1,"due":0}"#;
    good.replace(&format!("\"{field}\":1"), &format!("\"{field}\":{value}"))
}
