use contract::{PageIndex, Place, QuestionState, Section, SectionRole, Timestamp};
use feature_library::section_list;
use gateway_store::{PlacedQuestion, StoredSection};

fn at(page: u32, character: u32) -> Place {
    Place {
        page: PageIndex::new(page),
        character,
    }
}

fn section(title: &str, level: u8, start: Place) -> StoredSection {
    StoredSection {
        title: title.to_owned(),
        level,
        role: SectionRole::Other,
        start,
    }
}

/// Two at the top, the first with two below it.
fn two_chapters() -> [StoredSection; 4] {
    [
        section("a", 0, at(1, 0)),
        section("a1", 1, at(1, 50)),
        section("a2", 1, at(4, 0)),
        section("b", 0, at(9, 0)),
    ]
}

fn asked(place: Place) -> PlacedQuestion {
    PlacedQuestion {
        place: Some(place),
        state: QuestionState::Active,
        due: None,
    }
}

fn list(sections: &[StoredSection], questions: &[PlacedQuestion]) -> Vec<Section> {
    section_list(sections.to_vec(), questions, Timestamp::from_millis(100))
}

fn ends(sections: &[StoredSection]) -> Vec<Option<Place>> {
    list(sections, &[]).iter().map(|made| made.end).collect()
}

fn counts(sections: &[StoredSection], places: &[Place]) -> Vec<u32> {
    let questions: Vec<PlacedQuestion> = places.iter().map(|&place| asked(place)).collect();
    let made = list(sections, &questions);
    made.iter().map(|section| section.questions).collect()
}

#[test]
fn a_section_ends_where_the_next_of_its_level_or_above_starts() {
    let book = two_chapters();

    let got = ends(&book);

    assert_eq!(got, [Some(at(9, 0)), Some(at(4, 0)), Some(at(9, 0)), None]);
}

#[test]
fn an_end_goes_past_a_start_that_does_not_go_up() {
    let book = [
        section("a", 0, at(10, 0)),
        section("back", 0, at(3, 0)),
        section("twice", 0, at(10, 0)),
        section("c", 0, at(20, 0)),
    ];

    let got = ends(&book);

    assert_eq!(
        got,
        [Some(at(20, 0)), Some(at(10, 0)), Some(at(20, 0)), None]
    );
}

#[test]
fn a_section_does_not_end_after_the_one_it_is_in() {
    let book = [
        section("a", 0, at(1, 0)),
        section("a1", 1, at(2, 0)),
        section("a2", 1, at(30, 0)),
        section("b", 0, at(9, 0)),
    ];

    let got = ends(&book);

    assert_eq!(got[1], Some(at(9, 0)));
}

#[test]
fn a_question_counts_in_the_deepest_section_and_in_those_above() {
    let book = two_chapters();
    let places = [
        at(0, 5),
        at(1, 10),
        at(1, 50),
        at(3, 999),
        at(4, 0),
        at(12, 0),
    ];

    let got = counts(&book, &places);

    assert_eq!(got, [4, 2, 1, 1]);
}

#[test]
fn of_two_that_start_together_the_later_one_takes_the_question() {
    let book = [
        section("part", 0, at(2, 0)),
        section("chapter", 0, at(2, 0)),
        section("s", 1, at(2, 0)),
    ];

    assert_eq!(counts(&book, &[at(2, 7)]), [0, 1, 1]);
}

#[test]
fn a_stray_start_below_a_section_takes_nothing() {
    let book = [
        section("a", 0, at(10, 0)),
        section("stray", 1, at(1, 0)),
        section("a1", 1, at(12, 0)),
    ];

    assert_eq!(counts(&book, &[at(11, 0), at(13, 0)]), [2, 0, 1]);
}

#[test]
fn only_questions_of_the_book_that_are_kept_count() {
    let book = [section("a", 0, at(0, 0))];
    let state = |state, due| PlacedQuestion {
        state,
        due,
        ..asked(at(1, 0))
    };
    let due = |millis| Some(Timestamp::from_millis(millis));
    let questions = [
        state(QuestionState::Active, None),
        state(QuestionState::Active, due(100)),
        state(QuestionState::Active, due(101)),
        state(QuestionState::Suspended, None),
        state(QuestionState::Draft, None),
        state(QuestionState::Rejected, None),
        PlacedQuestion {
            place: None,
            ..asked(at(1, 0))
        },
    ];

    let made = list(&book, &questions);

    assert_eq!((made[0].questions, made[0].due), (4, 2));
}

#[test]
fn each_section_has_its_place_in_the_list_as_its_number() {
    let made = list(&two_chapters(), &[]);

    let got: Vec<u32> = made.iter().map(|section| section.number).collect();

    assert_eq!(got, [0, 1, 2, 3]);
}

#[test]
fn a_book_without_sections_has_an_empty_list() {
    assert_eq!(list(&[], &[asked(at(0, 0))]), []);
}
