use ui::{TreeMove, tree_move};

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
