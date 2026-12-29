use contract::{StudyCard, StudyCards};
use ui::{Walk, new_id, walk};

use crate::session::typed;

fn due(count: usize, left_out: u32) -> Walk {
    let card = StudyCard {
        question: new_id(),
        book: None,
        ask: typed(),
    };
    walk(&StudyCards {
        cards: vec![card; count],
        left_out,
    })
}

#[test]
fn today_names_how_many_stops_there_are() {
    for (count, title) in [
        (0, "Nothing is due"),
        (1, "One stop today"),
        (6, "Six stops today"),
        (12, "Twelve stops today"),
        (13, "13 stops today"),
        (200, "200 or more stops today"),
    ] {
        assert_eq!(due(count, 0).title, title, "{count}");
    }
}

#[test]
fn each_stop_has_a_numbered_lamp_and_the_last_holds_the_rest() {
    assert_eq!(due(0, 0).lamps, Vec::<String>::new());
    assert_eq!(due(3, 0).lamps, ["1", "2", "3"]);
    assert_eq!(due(6, 0).lamps, ["1", "2", "3", "4", "5", "6"]);
    assert_eq!(due(9, 0).lamps, ["1", "2", "3", "4", "5", "+4"]);
}

#[test]
fn questions_that_cannot_be_read_are_told() {
    assert_eq!(due(2, 0).note, None);
    assert_eq!(due(2, 1).note.as_deref(), Some("1 cannot be read."));
}
