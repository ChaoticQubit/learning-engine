use figure_labels::{Refusal, TooMuch, places};
use gateway_ocr::{Line, Span};

use crate::made::{alone, corners, drawn, found, holds, line, reading, sure_line, word};

fn placed(lines: Vec<Line>, label: &str, pixels: [f32; 4]) {
    let place = found(lines, &[label]).remove(0).expect(label);
    assert!(holds(place, pixels), "{label}: {place:?}");
    let wide = f64::from(place.right() - place.left());
    assert!(
        wide < f64::from(pixels[2] - pixels[0]) / 2.0 + 20.0,
        "{place:?}"
    );
}

fn refused(lines: Vec<Line>, label: &str, why: Refusal) {
    assert_eq!(found(lines, &[label]), [Err(why)], "{label}");
}

#[test]
fn one_word_is_placed_with_room_around_it() {
    let place = found(vec![line("Server", (300.0, 100.0))], &["server"]).remove(0);
    let place = place.expect("placed");
    assert!(holds(place, [298.0, 98.0, 362.0, 122.0]), "{place:?}");
}

#[test]
fn case_spacing_hyphens_and_line_breaks_make_no_difference() {
    let one = || {
        vec![
            line("Policy En-", (300.0, 100.0)),
            line("gine", (320.0, 124.0)),
        ]
    };
    placed(one(), "POLICY ENGINE", [300.0, 100.0, 400.0, 144.0]);
    placed(one(), "policy-engine", [300.0, 100.0, 400.0, 144.0]);
}

#[test]
fn a_label_of_three_lines_is_one_place() {
    let lines = vec![
        line("Continuous", (300.0, 100.0)),
        line("Diagnostics", (295.0, 124.0)),
        line("System", (320.0, 148.0)),
    ];
    let label = "Continuous diagnostics\nsystem";
    placed(lines, label, [295.0, 100.0, 405.0, 168.0]);
}

#[test]
fn a_label_that_is_not_there_is_not_found() {
    refused(
        vec![line("Server", (300.0, 100.0))],
        "Client",
        Refusal::NotFound,
    );
    refused(Vec::new(), "Client", Refusal::NotFound);
    refused(
        vec![line("Server", (300.0, 100.0))],
        " - ",
        Refusal::NotFound,
    );
}

#[test]
fn a_label_that_stands_twice_is_refused() {
    let lines = vec![
        line("Server", (100.0, 100.0)),
        line("server", (600.0, 400.0)),
    ];
    refused(lines, "Server", Refusal::MoreThanOnce);
}

#[test]
fn a_part_of_a_longer_label_is_refused() {
    let beside = vec![line("Policy Engine", (300.0, 100.0))];
    refused(beside, "Policy", Refusal::PartOfLonger);
    let split = vec![
        line("Policy", (300.0, 100.0)),
        line("Engine", (370.0, 100.0)),
    ];
    refused(split, "Engine", Refusal::PartOfLonger);
    let under = vec![
        line("Policy", (300.0, 100.0)),
        line("Engine", (300.0, 124.0)),
    ];
    refused(under, "Engine", Refusal::PartOfLonger);
    let glued = vec![line("DataStore", (300.0, 100.0))];
    refused(glued, "Store", Refusal::PartOfLonger);
}

#[test]
fn a_label_that_also_stands_inside_a_longer_one_is_refused() {
    let lines = vec![
        line("Engine", (100.0, 100.0)),
        line("Policy Engine", (600.0, 400.0)),
    ];
    refused(lines.clone(), "Engine", Refusal::MoreThanOnce);
    let long = found(lines, &["Policy Engine"]).remove(0);
    assert!(long.is_ok(), "the longer one is whole: {long:?}");
}

#[test]
fn a_number_without_its_point_is_not_the_label() {
    let lines = vec![line("15 mm", (300.0, 100.0))];
    refused(lines, "1.5 mm", Refusal::TooUnsure);
}

#[test]
fn a_number_below_zero_is_not_the_number_above_it() {
    for sign in ["-", "\u{2212}", "\u{2013}"] {
        let below = format!("{sign}100 V");
        let other = found(vec![line(&below, (300.0, 100.0))], &["100 V"]);
        assert!(other[0].is_err(), "{below}: {other:?}");
        let same = found(vec![line(&below, (300.0, 100.0))], &["-100 V"]);
        assert!(same[0].is_ok(), "{below}: {same:?}");
    }
}

#[test]
fn a_doubtful_reading_is_refused() {
    let lines = vec![sure_line("Server", (300.0, 100.0), 0.3)];
    refused(lines, "Server", Refusal::TooUnsure);
}

#[test]
fn a_word_that_the_picture_cuts_off_is_refused() {
    let lines = vec![line("Server", (0.0, 100.0))];
    refused(lines, "Server", Refusal::TooUnsure);
}

#[test]
fn turned_text_is_refused() {
    let points = [
        [300.0, 200.0],
        [300.0, 140.0],
        [320.0, 140.0],
        [320.0, 200.0],
    ];
    let turned = gateway_ocr::Corners::fitted(points, 1_200, 800).expect("corners");
    let lines = vec![alone("Server", turned, 1.0)];
    refused(lines, "Server", Refusal::TooUnsure);
}

#[test]
fn a_line_whose_words_miss_letters_is_refused() {
    let all = corners(300.0, 100.0, 130.0, 20.0);
    let whole = Span::line("Policy Engine".to_owned(), all, 1.0).expect("a line");
    let part = word("Policy", corners(300.0, 100.0, 60.0, 20.0), 1.0);
    let lines = vec![Line::new(whole, vec![part])];
    refused(lines.clone(), "Policy Engine", Refusal::TooUnsure);
    refused(lines, "Policy", Refusal::PartOfLonger);
}

#[test]
fn a_second_reading_with_a_slip_makes_the_label_unsure() {
    let lines = vec![
        line("Gateway", (100.0, 100.0)),
        line("Gatevay", (600.0, 400.0)),
    ];
    refused(lines, "Gateway", Refusal::TooUnsure);
    let lines = vec![line("Gatevay", (100.0, 100.0))];
    refused(lines, "Gateway", Refusal::TooUnsure);
}

#[test]
fn two_labels_one_letter_apart_are_both_placed() {
    let lines = vec![
        line("Sensor A", (100.0, 100.0)),
        line("Sensor B", (600.0, 400.0)),
    ];
    let both = found(lines, &["Sensor A", "Sensor B"]);
    assert!(both.iter().all(Result::is_ok), "{both:?}");
}

#[test]
fn labels_of_the_same_letters_are_refused() {
    let lines = vec![line("Data Store", (300.0, 100.0))];
    let both = found(lines, &["Data Store", "data-store"]);
    assert_eq!(both, [Err(Refusal::SameAsAnother); 2]);
}

/// Rows far enough apart that a word beside the middle one is no part of the
/// label, though the box around all three rows holds it.
#[test]
fn a_cover_that_would_hide_another_label_refuses_both() {
    let lines = vec![
        line("Continuous Monitoring", (300.0, 100.0)),
        line("of", (400.0, 134.0)),
        line("Critical Assets", (320.0, 168.0)),
        line("Log", (300.0, 134.0)),
    ];
    let both = found(lines, &["Continuous Monitoring of Critical Assets", "Log"]);
    assert_eq!(both, [Err(Refusal::Crowded); 2]);
}

#[test]
fn small_covers_that_would_meet_with_room_added_are_refused() {
    let small = |text, top| alone(text, corners(300.0, top, 60.0, 10.0), 1.0);
    let lines = vec![small("Server", 100.0), small("Client", 116.0)];
    let both = found(lines, &["Server", "Client"]);
    assert_eq!(both, [Err(Refusal::Crowded); 2]);
}

#[test]
fn labels_apart_are_both_placed_and_neither_hides_the_other() {
    let lines = vec![
        line("Server", (300.0, 100.0)),
        line("Client", (300.0, 160.0)),
    ];
    let both = found(lines, &["Server", "Client"]);
    let [Ok(server), Ok(client)] = both[..] else {
        panic!("not placed: {both:?}");
    };
    assert!(server.bottom() < client.top(), "{server:?} {client:?}");
}

#[test]
fn over_the_bounds_is_an_error() {
    let labels = vec!["a"; figure_labels::MOST_LABELS + 1];
    let empty = reading(Vec::new());
    assert_eq!(places(&empty, drawn(), &labels), Err(TooMuch));
}

/// The row below holds a word that would end the label too.
#[test]
fn a_label_in_one_row_is_not_read_a_second_time_into_the_row_below() {
    let lines = vec![
        line("Sensor data", (300.0, 100.0)),
        line("data", (370.0, 134.0)),
    ];
    let place = found(lines, &["Sensor data"]).remove(0).expect("placed");
    assert!(holds(place, [300.0, 100.0, 410.0, 120.0]), "{place:?}");
    assert!(place.bottom() < 267.0, "one row: {place:?}");
}

/// A recogniser reads slanted text badly, so a second copy of a label may
/// stand there unread.
#[test]
fn a_figure_with_slanted_text_places_nothing() {
    let slanted = |left: f32| {
        let points = [
            [left, 700.0],
            [left + 40.0, 660.0],
            [left + 54.0, 674.0],
            [left + 14.0, 714.0],
        ];
        let place = gateway_ocr::Corners::fitted(points, 1_200, 800).expect("corners");
        alone("tick", place, 1.0)
    };
    let mut lines = vec![line("Server", (300.0, 100.0))];
    lines.extend([slanted(100.0), slanted(200.0), slanted(300.0)]);
    refused(lines, "Server", Refusal::TooUnsure);
}

#[test]
fn a_label_of_two_letters_is_too_easily_missed_a_second_time() {
    refused(vec![line("AI", (300.0, 100.0))], "AI", Refusal::TooUnsure);
}

/// The second copy is read with several letters that are not there.
#[test]
fn a_second_copy_read_badly_makes_the_label_unsure() {
    let lines = vec![
        line("6\" standard pipe", (100.0, 100.0)),
        line("6iio standard pipe", (600.0, 400.0)),
    ];
    refused(lines, "6\" standard pipe", Refusal::TooUnsure);
}
