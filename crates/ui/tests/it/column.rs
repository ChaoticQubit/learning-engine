use contract::PageSize;
use ui::Column;

fn size(width: f32, height: f32) -> PageSize {
    PageSize { width, height }
}

/// Three pages: tall, wide, tall.
fn column() -> Column {
    let sizes = [size(100.0, 200.0), size(200.0, 100.0), size(100.0, 100.0)];
    Column::new(&sizes, 3)
}

#[test]
fn a_page_begins_under_the_pages_and_gaps_above_it() {
    let tops: Vec<f64> = (0..3).map(|page| column().top(page, 100.0, 10.0)).collect();
    assert_eq!(tops, [0.0, 210.0, 270.0]);
    assert!((column().ratio(1) - 0.5).abs() < 1e-9);
}

#[test]
fn a_height_in_the_book_is_a_page_and_a_part_of_it() {
    let column = column();
    for (y, page, down) in [
        (-50.0, 0, 0.0),
        (0.0, 0, 0.0),
        (100.0, 0, 0.5),
        (205.0, 0, 1.0),
        (210.0, 1, 0.0),
        (320.0, 2, 0.5),
        (9_000.0, 2, 1.0),
    ] {
        let spot = column.spot(y, 100.0, 10.0);
        assert_eq!(spot.page, page, "{y}");
        assert!((spot.down - down).abs() < 1e-9, "{y}: {}", spot.down);
    }
}

#[test]
fn a_part_of_a_page_stands_where_it_was_found() {
    let spot = column().spot(235.0, 100.0, 10.0);
    assert!((column().height_of(spot, 100.0, 10.0) - 235.0).abs() < 1e-9);
}

#[test]
fn a_book_without_told_sizes_is_laid_out_as_sheets_of_paper() {
    let column = Column::new(&[], 700);
    assert_eq!(column.count(), 700);
    assert!(column.ratio(699) > 1.2 && column.ratio(699) < 1.6);
}

#[test]
fn a_size_that_makes_no_page_is_kept_within_bounds() {
    let sizes = [size(0.0, 100.0), size(1.0, 100_000.0), size(f32::NAN, 1.0)];
    let column = Column::new(&sizes, 3);
    for page in 0..3 {
        assert!((0.1..=10.0).contains(&column.ratio(page)), "{page}");
    }
}
