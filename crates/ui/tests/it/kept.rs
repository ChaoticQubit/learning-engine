use ui::{Kept, Position, opening};

fn kept() -> Kept {
    Kept {
        at: 21,
        spot: Position {
            page: 20,
            down: 0.75,
        },
    }
}

#[test]
fn what_is_kept_is_read_back() {
    assert_eq!(Kept::parse(&kept().written()), Some(kept()));
    for wrong in ["", "1", "1:2", "a:b:c", "1:2:NaN", "1:2:3:4", "1:2:-1"] {
        assert_eq!(Kept::parse(wrong), None, "{wrong}");
    }
}

#[test]
fn a_book_opens_where_it_was_left() {
    assert_eq!(opening(None, Some(kept()), 100), kept().spot);
    assert_eq!(opening(Some(21), Some(kept()), 100), kept().spot);
}

#[test]
fn an_address_of_another_page_opens_that_page() {
    let top = |page| Position { page, down: 0.0 };
    assert_eq!(opening(Some(5), Some(kept()), 100), top(5));
    assert_eq!(opening(Some(5), None, 100), top(5));
    assert_eq!(opening(Some(500), None, 100), top(99));
    assert_eq!(opening(Some(0), Some(kept()), 100), top(0));
    assert_eq!(opening(None, Some(kept()), 10), top(0));
    assert_eq!(opening(None, None, 100), top(0));
}
