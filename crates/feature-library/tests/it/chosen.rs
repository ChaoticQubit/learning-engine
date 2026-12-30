use std::sync::Arc;

use contract::{BookId, Chosen, PageIndex, Place, Scope, SectionRole, StudyScope};
use feature_library::{Library, LibraryError, section_list, section_spans};
use gateway_store::{LibraryStore, Part, PlacedQuestion, Span, StoredSection};
use testkit::samples::{self, scope};
use testkit::{MemoryStore, run};

use crate::fake::Reader;

fn at(page: u32, character: u32) -> Place {
    Place {
        page: PageIndex::new(page),
        character,
    }
}

fn section(level: u8, start: Place) -> StoredSection {
    StoredSection {
        title: "t".to_owned(),
        level,
        role: SectionRole::Other,
        start,
    }
}

fn span(from: Place, to: Option<Place>) -> Span {
    Span { from, to }
}

/// Two at the top, the first with two below it.
fn two_chapters() -> [StoredSection; 4] {
    [
        section(0, at(1, 0)),
        section(1, at(1, 50)),
        section(1, at(4, 0)),
        section(0, at(9, 0)),
    ]
}

#[test]
fn a_section_takes_in_what_is_below_it_and_nothing_counts_twice() {
    for chosen in [&[0][..], &[2, 0, 2, 1]] {
        let got = section_spans(&two_chapters(), chosen);

        assert_eq!(got, Some(vec![span(at(1, 0), Some(at(9, 0)))]));
    }
}

#[test]
fn sections_apart_keep_their_own_spans_and_the_last_is_open() {
    let got = section_spans(&two_chapters(), &[1, 3]);

    let want = vec![span(at(1, 50), Some(at(4, 0))), span(at(9, 0), None)];
    assert_eq!(got, Some(want));
}

#[test]
fn a_number_past_the_list_has_no_spans() {
    assert_eq!(section_spans(&two_chapters(), &[1, 4]), None);
    assert_eq!(section_spans(&[], &[0]), None);
}

/// Trees with starts that go back, fall together or stray.
fn odd_trees() -> Vec<Vec<StoredSection>> {
    let tree = |entries: &[(u8, u32)]| {
        let made = entries
            .iter()
            .map(|&(level, page)| section(level, at(page, 0)));
        made.collect()
    };
    vec![
        tree(&[(0, 10), (0, 3), (0, 10), (0, 20)]),
        tree(&[(0, 1), (1, 2), (1, 30), (0, 9)]),
        tree(&[(0, 2), (0, 2), (1, 2)]),
        tree(&[(0, 10), (1, 1), (1, 12)]),
        tree(&[(1, 5), (2, 7), (0, 6), (2, 8), (1, 7), (0, 4)]),
    ]
}

#[test]
fn a_span_holds_exactly_the_places_that_count_in_its_section() {
    let places: Vec<Place> = (0..35)
        .flat_map(|page| [at(page, 0), at(page, 9)])
        .collect();
    for sections in odd_trees() {
        let number = u32::try_from(sections.len()).expect("a short list");
        for chosen in 0..number {
            let spans = section_spans(&sections, &[chosen]).expect("a number of the list");
            for &place in &places {
                let holds = |span: &Span| span.from <= place && span.to.is_none_or(|to| place < to);
                let question = PlacedQuestion {
                    place: Some(place),
                    state: contract::QuestionState::Active,
                    due: None,
                };
                let listed = section_list(sections.clone(), &[question], samples::book(1).added);
                let counted = listed[chosen as usize].questions == 1;
                let got = spans.iter().any(holds);
                assert_eq!(got, counted, "{chosen} at {place:?} of {sections:?}");
            }
        }
    }
}

/// A library with books 1 and 2, of which the first has two chapters.
fn shelf() -> Library {
    let store = Arc::new(MemoryStore::default());
    for number in [1, 2] {
        let book = samples::book(number);
        let pages = [samples::page(0, "one")];
        run(store.add_book(&scope(1), &book, &pages, &[])).expect("added");
    }
    let first = samples::book(1).id;
    run(store.set_sections(&scope(1), first, &two_chapters())).expect("kept");
    Library::new(store.clone(), store, Arc::new(Reader))
}

fn parts(learner: &Scope, chosen: &[(u64, Option<u32>)]) -> Result<Vec<Part>, LibraryError> {
    let chosen = chosen.iter().map(|&(book, section)| Chosen {
        book: samples::book(book).id,
        section,
        marked: false,
    });
    let choice = StudyScope(chosen.collect());
    run(shelf().parts(learner, &choice))
}

fn part(book: u64, spans: Option<Vec<Span>>) -> Part {
    let book: BookId = samples::book(book).id;
    Part {
        book,
        spans,
        marked: false,
    }
}

#[test]
fn each_chosen_book_is_one_part() {
    let got = parts(&scope(1), &[(2, None), (1, Some(1)), (1, Some(3))]);

    let spans = vec![span(at(1, 50), Some(at(4, 0))), span(at(9, 0), None)];
    assert_eq!(got, Ok(vec![part(1, Some(spans)), part(2, None)]));
}

#[test]
fn a_whole_book_takes_the_place_of_its_sections() {
    let got = parts(&scope(1), &[(1, Some(1)), (1, None), (1, None)]);

    assert_eq!(got, Ok(vec![part(1, None)]));
}

#[test]
fn nothing_chosen_is_no_part() {
    assert_eq!(parts(&scope(1), &[]), Ok(Vec::new()));
}

#[test]
fn a_section_that_is_not_there_is_refused_also_beside_its_whole_book() {
    let gone = Err(LibraryError::SectionGone);

    assert_eq!(parts(&scope(1), &[(1, Some(4))]), gone);
    assert_eq!(parts(&scope(1), &[(2, Some(0))]), gone);
    assert_eq!(parts(&scope(1), &[(1, None), (1, Some(4))]), gone);
}

#[test]
fn a_book_the_learner_does_not_have_is_not_found() {
    let not_found = Err(LibraryError::Store(gateway_store::StoreError::NotFound));

    assert_eq!(parts(&scope(1), &[(3, None)]), not_found);
    assert_eq!(parts(&scope(2), &[(1, None)]), not_found);
    assert_eq!(parts(&scope(2), &[(1, Some(0))]), not_found);
}

#[test]
fn a_thousand_things_may_be_chosen_and_no_more() {
    let chosen = vec![(1, Some(1)); 1001];

    assert!(parts(&scope(1), &chosen[..1000]).is_ok());
    assert_eq!(parts(&scope(1), &chosen), Err(LibraryError::TooMuchChosen));
}

#[test]
fn the_questions_of_marks_are_chosen_apart_from_the_rest_of_their_book() {
    let book = samples::book(1).id;
    let chosen = |section, marked| Chosen {
        book,
        section,
        marked,
    };
    let choice = StudyScope(vec![
        chosen(None, true),
        chosen(None, false),
        chosen(None, true),
    ]);

    let got = run(shelf().parts(&scope(1), &choice)).expect("parts");

    let marks = Part {
        marked: true,
        ..part(1, None)
    };
    assert_eq!(got, [part(1, None), marks]);
}
