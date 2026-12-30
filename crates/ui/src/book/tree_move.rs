/// Where a key takes the learner in a tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeMove {
    Previous,
    Next,
    /// Opens the row, or closes it.
    Toggle,
    Parent,
}

pub fn tree_move(key: &str, expandable: bool, open: bool) -> Option<TreeMove> {
    match key {
        "ArrowUp" => Some(TreeMove::Previous),
        "ArrowDown" => Some(TreeMove::Next),
        "ArrowRight" if expandable && !open => Some(TreeMove::Toggle),
        "ArrowRight" if expandable => Some(TreeMove::Next),
        "ArrowLeft" if open => Some(TreeMove::Toggle),
        "ArrowLeft" => Some(TreeMove::Parent),
        _ => None,
    }
}

/// The row that `here` is in: the nearest earlier one of a lower depth.
pub fn row_above(depths: &[u8], here: usize) -> Option<usize> {
    let own = depths.get(here)?;
    depths[..here].iter().rposition(|depth| depth < own)
}
