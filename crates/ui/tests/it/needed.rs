use ui::{flung, needed, next_to_load};

#[test]
fn the_page_in_view_comes_first_then_what_else_is_seen_then_the_neighbours() {
    assert_eq!(needed(4, 6, 5, 100), [5, 4, 6, 7, 3]);
    assert_eq!(needed(0, 0, 0, 100), [0, 1]);
    assert_eq!(needed(99, 99, 99, 100), [99, 98]);
}

#[test]
fn one_page_is_asked_for_at_a_time_until_all_needed_are_held() {
    let wanted = needed(4, 4, 4, 100);
    assert_eq!(next_to_load(&wanted, |_| false), Some(4));
    assert_eq!(next_to_load(&wanted, |page| page == 4), Some(5));
    assert_eq!(next_to_load(&wanted, |_| true), None);
}

#[test]
fn a_scroll_through_700_pages_never_needs_more_than_a_few() {
    for at in 0..700 {
        assert!(needed(at, (at + 1).min(699), at, 700).len() <= 4);
    }
}

#[test]
fn a_fast_scroll_is_waited_out_and_a_slow_one_is_not() {
    assert!(flung(5000.0, 800.0));
    assert!(flung(-400.0, 800.0));
    assert!(!flung(40.0, 800.0));
}
