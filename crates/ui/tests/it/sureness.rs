use ui::{SURE_FROM, is_sure};

use crate::marks::mark;

#[test]
fn a_mark_at_the_edge_is_sure_and_one_below_it_is_not() {
    let mut edge = mark(1);
    edge.found.sure = SURE_FROM.try_into().expect("a sureness");
    assert!(is_sure(&edge));
    edge.found.sure = (SURE_FROM - 0.001).try_into().expect("a sureness");
    assert!(!is_sure(&edge));
}
