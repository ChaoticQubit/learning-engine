use figure_labels::{Place, Refusal, agreed};

use crate::made::{holds, line, placed};

type Read = Vec<Result<Place, Refusal>>;

const LABELS: [&str; 2] = ["Server", "Client"];

/// Both labels from the same left side, and how far down each stands.
fn read(tops: [f32; 2]) -> Read {
    let lines = LABELS.iter().zip(tops);
    let lines = lines.map(|(label, top)| line(label, (300.0, top)));
    let read = placed(lines.collect(), &LABELS);
    assert!(read.iter().all(Result::is_ok), "{read:?}");
    read
}

#[test]
fn a_place_that_two_readings_give_covers_what_either_covers() {
    let both = agreed(&read([100.0, 400.0]), &read([104.0, 396.0]));
    let [Ok(server), Ok(client)] = both[..] else {
        panic!("{both:?}");
    };
    assert!(holds(server, [300.0, 100.0, 360.0, 124.0]), "{server:?}");
    assert!(holds(client, [300.0, 396.0, 360.0, 420.0]), "{client:?}");
}

#[test]
fn a_label_that_one_reading_refuses_is_refused() {
    let one = placed(vec![line("Server", (300.0, 100.0))], &LABELS);
    let other = placed(vec![line("Client", (300.0, 400.0))], &LABELS);
    assert_eq!(agreed(&one, &other), [Err(Refusal::NotFound); 2]);
}

#[test]
fn two_places_apart_are_two_copies() {
    let both = agreed(&read([100.0, 400.0]), &read([200.0, 400.0]));
    assert_eq!(both[0], Err(Refusal::MoreThanOnce));
    assert!(both[1].is_ok(), "{both:?}");
}

#[test]
fn a_cover_that_reaches_another_label_only_when_put_together_refuses_both() {
    let both = agreed(&read([100.0, 141.0]), &read([129.0, 170.0]));
    assert_eq!(both, [Err(Refusal::Crowded); 2]);
}

#[test]
fn covers_may_come_close_as_long_as_no_word_is_reached() {
    let both = agreed(&read([100.0, 131.0]), &read([100.5, 131.5]));
    let [Ok(server), Ok(client)] = both[..] else {
        panic!("{both:?}");
    };
    assert!(client.top() - server.bottom() < 2.0, "{both:?}");
}
