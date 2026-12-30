use ui::{TreeMove, row_above, tree_move};

#[test]
fn the_arrows_walk_open_and_close_the_tree() {
    let moved = |key, expandable, open| tree_move(key, expandable, open);

    assert_eq!(moved("ArrowDown", false, false), Some(TreeMove::Next));
    assert_eq!(moved("ArrowUp", true, true), Some(TreeMove::Previous));
    assert_eq!(moved("ArrowRight", true, false), Some(TreeMove::Toggle));
    assert_eq!(moved("ArrowRight", true, true), Some(TreeMove::Next));
    assert_eq!(moved("ArrowLeft", true, true), Some(TreeMove::Toggle));
    assert_eq!(moved("ArrowLeft", true, false), Some(TreeMove::Parent));
    assert_eq!(moved("ArrowRight", false, false), None);
    assert_eq!(moved("a", true, true), None);
}

#[test]
fn the_row_above_is_the_nearest_earlier_one_of_a_lower_depth() {
    let depths = [0, 1, 2, 3, 4, 5, 5, 1];

    assert_eq!(row_above(&depths, 5), Some(4));
    assert_eq!(row_above(&depths, 6), Some(4));
    assert_eq!(row_above(&depths, 7), Some(0));
    assert_eq!(row_above(&depths, 0), None);
    assert_eq!(row_above(&depths, 8), None);
}

#[test]
fn a_depth_of_two_digits_is_a_number_too() {
    let depths: Vec<u8> = (0..=11).collect();

    assert_eq!(row_above(&depths, 10), Some(9));
}
