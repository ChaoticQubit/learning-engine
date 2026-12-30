use contract::Grade;
use ui::{Light, Strip, light_of, round_spot, strip};

fn plates(shown: &Strip) -> Vec<&str> {
    shown.stops.iter().map(|stop| stop.plate.as_str()).collect()
}

fn here(shown: &Strip) -> Vec<bool> {
    shown.stops.iter().map(|stop| stop.here).collect()
}

#[test]
fn a_round_has_one_lamp_for_each_question_up_to_six() {
    assert_eq!(plates(&strip(&[], 0, 1)), ["1"]);
    assert_eq!(plates(&strip(&[], 0, 6)), ["1", "2", "3", "4", "5", "6"]);
    assert_eq!(plates(&strip(&[], 0, 20)), ["1", "2", "3", "4", "5", "6"]);
}

#[test]
fn a_long_round_shows_the_two_stops_behind_the_walker() {
    let lit = [Light::Lit; 9];
    assert_eq!(
        plates(&strip(&lit, 9, 20)),
        ["8", "9", "10", "11", "12", "13"]
    );
    assert_eq!(
        here(&strip(&lit, 9, 20)),
        [false, false, true, false, false, false]
    );
    assert_eq!(
        plates(&strip(&[], 19, 20)),
        ["15", "16", "17", "18", "19", "20"]
    );
}

#[test]
fn a_lamp_says_how_its_question_ended() {
    let shown = strip(&[Light::Lit, Light::Out], 1, 3);
    let lights: Vec<Light> = shown.stops.iter().map(|stop| stop.light).collect();
    assert_eq!(lights, [Light::Lit, Light::Out, Light::Low]);
}

#[test]
fn the_walker_stands_at_the_stop_being_asked_and_ends_at_the_house() {
    assert_eq!(strip(&[], 0, 7).walker, round_spot(0, 6));
    assert_eq!(strip(&[Light::Lit; 4], 4, 10).walker, round_spot(2, 6));
    let done = strip(&[Light::Lit; 7], 7, 7);
    assert!(here(&done).iter().all(|at| !at));
    assert!(done.walker.x > round_spot(5, 6).x);
}

#[test]
fn a_few_lamps_stand_apart_over_the_whole_way() {
    assert_eq!(
        round_spot(0, 1).x,
        f64::midpoint(round_spot(0, 6).x, round_spot(5, 6).x)
    );
    assert_eq!(round_spot(0, 2).x, round_spot(0, 6).x);
    assert_eq!(round_spot(1, 2).x, round_spot(5, 6).x);
}

#[test]
fn only_a_whole_answer_lights_a_lamp() {
    assert_eq!(light_of(Some(Grade::Good), false), Light::Lit);
    assert_eq!(light_of(Some(Grade::Good), true), Light::Out);
    assert_eq!(light_of(Some(Grade::Again), false), Light::Out);
    assert_eq!(light_of(None, false), Light::Low);
}
