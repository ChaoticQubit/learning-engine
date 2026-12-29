use uuid::Uuid;

use ui::{Cover, Mood, Spot, hill, smooth, today_spot, today_trail};

#[test]
fn a_curve_goes_through_every_point_it_is_given() {
    let path = smooth(&[(0.0, 10.0), (30.0, 40.0), (60.0, 10.0)]);
    assert_eq!(
        path,
        "M0.0 10.0 C5.0 15.0 20.0 40.0 30.0 40.0 C40.0 40.0 55.0 15.0 60.0 10.0"
    );
}

#[test]
fn a_curve_needs_a_point() {
    assert_eq!(smooth(&[]), "");
}

#[test]
fn a_hill_is_closed_down_to_the_ground() {
    let path = hill(1000.0, 200.0, 0.5, 10.0, 0.0);
    assert!(path.starts_with("M0.0 100.0 C"), "{path}");
    assert!(path.ends_with(" L1000 200 L0 200z"), "{path}");
}

#[test]
fn lamps_stand_on_the_trail_from_left_to_right() {
    let trail = today_trail();
    let spots: Vec<Spot> = (0..6).map(today_spot).collect();
    assert!(spots.windows(2).all(|pair| pair[0].x < pair[1].x));
    for spot in spots {
        assert!(trail.contains(&(spot.x, spot.y)), "{spot:?}");
    }
}

#[test]
fn every_mood_has_its_own_words_and_look() {
    let moods = [
        Mood::Idle,
        Mood::Glad,
        Mood::Sad,
        Mood::Chewing,
        Mood::Asleep,
    ];
    let words: Vec<&str> = moods.iter().map(|mood| mood.words()).collect();
    let looks: Vec<&str> = moods.iter().map(|mood| mood.class()).collect();
    assert_eq!(
        words,
        [
            "waiting",
            "delighted, lantern lit",
            "ears down, lantern out",
            "chewing on a page",
            "asleep"
        ]
    );
    assert_eq!(looks, ["idle", "up", "down", "chew", "nap"]);
}

#[test]
fn a_book_keeps_its_cover() {
    let covers: Vec<Cover> = (0..6).map(|n| Cover::of(Uuid::from_u128(n))).collect();
    assert_eq!(covers[0], covers[3]);
    assert_ne!(covers[0], covers[1]);
    assert_ne!(covers[1], covers[2]);
}

#[test]
fn a_spot_is_said_in_shares_for_the_page() {
    let spot = Spot { x: 0.34, y: 0.5 };
    assert_eq!(spot.shares(), ("34.0%".to_owned(), "50.0%".to_owned()));
}
