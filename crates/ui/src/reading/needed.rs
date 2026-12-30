/// The pages to hold while `first` to `last` are seen and `at` is read, in the
/// order to load them in.
pub fn needed(first: u32, last: u32, at: u32, count: u32) -> Vec<u32> {
    let seen = (first..=last).filter(|page| *page != at);
    let beside = [last.checked_add(1), first.checked_sub(1)];
    let pages = [at].into_iter().chain(seen);
    let pages = pages.chain(beside.into_iter().flatten());
    pages.filter(|page| *page < count).collect()
}

/// The page to ask for now, one at a time.
pub fn next_to_load(needed: &[u32], held: impl Fn(u32) -> bool) -> Option<u32> {
    needed.iter().copied().find(|page| !held(*page))
}

/// Whether one step of a scroll went so far that more is likely to follow.
pub fn flung(moved: f64, view: f64) -> bool {
    moved.abs() > view / 4.0
}
