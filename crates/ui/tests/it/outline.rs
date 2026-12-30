use std::collections::BTreeSet;

use contract::SectionRole;
use ui::Outline;

use crate::shelf_of::section;

fn three_levels() -> Outline {
    Outline::new(vec![
        section(0, 0, 5),
        section(1, 1, 3),
        section(2, 2, 1),
        section(3, 1, 0),
        section(4, 0, 0),
    ])
}

#[test]
fn a_section_holds_what_stands_below_it_until_the_next_of_its_level() {
    let outline = three_levels();

    assert_eq!(outline.children(None), [0, 4]);
    assert_eq!(outline.children(Some(0)), [1, 3]);
    assert_eq!(outline.children(Some(1)), [2]);
    assert_eq!(outline.parent(2), Some(1));
    assert_eq!(outline.parent(4), None);
}

#[test]
fn only_what_is_open_is_listed() {
    let outline = three_levels();
    let listed = |open: &[usize]| {
        let open = open.iter().copied().collect::<BTreeSet<_>>();
        let lines = outline.visible(&open);
        lines
            .iter()
            .map(|line| (line.at, line.depth))
            .collect::<Vec<_>>()
    };

    assert_eq!(listed(&[]), [(0, 0), (4, 0)]);
    assert_eq!(listed(&[0]), [(0, 0), (1, 1), (3, 1), (4, 0)]);
    assert_eq!(listed(&[1]), [(0, 0), (4, 0)]);
    assert_eq!(listed(&[0, 1]), [(0, 0), (1, 1), (2, 2), (3, 1), (4, 0)]);
}

#[test]
fn front_and_back_matter_stay_away_unless_they_hold_questions() {
    let mut front = section(0, 0, 0);
    front.role = SectionRole::FrontMatter;
    let mut index = section(2, 0, 2);
    index.role = SectionRole::BackMatter;

    let outline = Outline::new(vec![front, section(1, 0, 0), index]);

    assert_eq!(outline.children(None), [1, 2]);
}

#[test]
fn a_level_that_is_skipped_still_goes_below_the_section_before_it() {
    let outline = Outline::new(vec![section(0, 0, 0), section(1, 3, 0), section(2, 1, 0)]);

    assert_eq!(outline.children(Some(0)), [1, 2]);
}

#[test]
fn only_a_chapter_or_a_part_is_called_one() {
    let mut other = section(1, 1, 0);
    other.role = SectionRole::Other;
    let mut part = section(2, 0, 0);
    part.role = SectionRole::Part;

    let outline = Outline::new(vec![section(0, 0, 0), other, part]);

    assert_eq!(outline.kind(0), "chapter");
    assert_eq!(outline.kind(1), "section");
    assert_eq!(outline.kind(2), "part");
}

#[test]
fn the_trail_takes_the_chapters_and_goes_past_a_single_wrapper() {
    let mut wrapper = section(1, 0, 5);
    wrapper.role = SectionRole::Other;
    let mut chapter = vec![section(0, 0, 5), section(1, 1, 5)];
    chapter[1].role = SectionRole::Other;
    let wrapped = Outline::new(vec![
        section(0, 0, 0),
        wrapper,
        section(2, 1, 2),
        section(3, 1, 0),
        section(4, 1, 3),
    ]);
    let plain = Outline::new(vec![section(0, 0, 2), section(1, 0, 1)]);
    let alone = Outline::new(vec![section(0, 0, 2)]);

    assert_eq!(wrapped.stops(), [2, 4]);
    assert_eq!(plain.stops(), [0, 1]);
    assert_eq!(alone.stops(), [0]);
    assert_eq!(
        Outline::new(chapter).stops(),
        [0],
        "a chapter is not gone past"
    );
}

#[test]
fn reading_starts_at_the_open_section_and_else_where_the_book_was_left() {
    let outline = three_levels();
    let first = outline.section(1).expect("a section").start.page.get();

    assert_eq!(outline.reading(None), None);
    assert_eq!(outline.reading(Some(1)), Some(first));
    assert_eq!(outline.reading(Some(99)), None);
    assert_ne!(first, 0);
}
