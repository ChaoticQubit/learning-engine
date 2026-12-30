use contract::CharRange;
use feature_drafts::runs;

fn ranges(spans: &[(u32, u32)]) -> Vec<CharRange> {
    let range = |&(start, end): &(u32, u32)| CharRange::new(start, end).expect("a range");
    spans.iter().map(range).collect()
}

#[test]
fn ranges_near_each_other_are_one_run() {
    let near = ranges(&[(0, 10), (11, 40), (240, 260)]);
    assert_eq!(runs(&near), vec![near]);
}

#[test]
fn ranges_far_apart_are_a_run_each() {
    let far = ranges(&[(0, 10), (12, 20), (221, 230), (900, 910)]);
    let want = vec![
        ranges(&[(0, 10), (12, 20)]),
        ranges(&[(221, 230)]),
        ranges(&[(900, 910)]),
    ];
    assert_eq!(runs(&far), want);
}

#[test]
fn no_ranges_are_no_run() {
    assert!(runs(&[]).is_empty());
}
