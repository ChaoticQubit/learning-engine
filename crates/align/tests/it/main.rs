mod books;
mod pages;
mod ranges;
mod spread;
mod words;

use align::{Found, PageMatch};

fn one(found: Found) -> PageMatch {
    match found {
        Found::One(found) => found,
        other => panic!("expected one page, got {other:?}"),
    }
}

fn pages_of(found: &Found) -> Vec<u32> {
    let matches = match found {
        Found::One(one) => std::slice::from_ref(one),
        Found::Several(several) => several,
        Found::NoneFits => &[],
    };
    let mut pages: Vec<u32> = matches.iter().map(|one| one.page().get()).collect();
    pages.sort_unstable();
    pages
}
