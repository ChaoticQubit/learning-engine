use contract::{Mark, NewMark, PageIndex};

/// The marks of `found` that are not saved yet. `saved` holds the marks of the
/// same book and page, in any state. A mark is saved already when its id is,
/// or when a saved mark of its kind covers 80% or more of its characters.
pub fn unsaved<'a>(page: PageIndex, found: &'a [NewMark], saved: &[Mark]) -> Vec<&'a NewMark> {
    let of_page = saved.iter().all(|mark| mark.page == page);
    assert!(of_page, "a mark of another page");
    found
        .iter()
        .filter(|new| !saved.iter().any(|old| same_mark(new, &old.found)))
        .collect()
}

fn same_mark(new: &NewMark, old: &NewMark) -> bool {
    let shared = new.ranges.shared(&old.ranges);
    new.id == old.id || (new.kind == old.kind && shared * 5 >= new.ranges.characters() * 4)
}

/// Sorts marks by page, then by where they start on it, then by id.
pub fn in_page_order(marks: &mut [Mark]) {
    marks.sort_by_key(|mark| {
        let start = mark.found.ranges.as_slice().first().map(|one| one.start());
        (mark.page, start, mark.found.id)
    });
}
