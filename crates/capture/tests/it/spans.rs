use capture::{CaptureError, Frame, MarkKind, PageSpan, PageWords, ReadLine, ReadWord, find_marks};

use crate::page::{Page, Stroke, draw, highlight, underline, words};
use crate::underline::{COUNT, marks_of, only, underlined};

/// Makes one read word of those from `from` to `to`, as a reading does with
/// words that a long dash joins.
fn join(line: &mut ReadLine, [from, to]: [usize; 2]) {
    let first = &line.words[from];
    let last = &line.words[to];
    let [a, b] = [first.corners, last.corners];
    let start = first.page_words.expect("of the page").words().start;
    let end = last.page_words.expect("of the page").words().end;
    let joined = ReadWord {
        corners: [a[0], b[1], b[2], a[3]],
        page_words: PageSpan::of(start..end),
    };
    line.words.splice(from..=to, [joined]);
}

#[test]
fn a_line_under_a_read_word_marks_every_page_word_it_stands_for() {
    let mut page = Page::new();
    underline(&mut page, 3, [2, 4], Stroke::PENCIL);
    join(&mut page.lines[3], [2, 4]);

    assert_eq!(underlined(&page), [words(3, [2, 4])]);
}

#[test]
fn a_line_that_runs_on_from_such_a_word_is_one_mark() {
    let mut page = Page::new();
    underline(&mut page, 4, [1, 5], Stroke::PENCIL);
    join(&mut page.lines[4], [2, 3]);

    assert_eq!(underlined(&page), [words(4, [1, 5])]);
}

#[test]
fn a_highlight_over_such_a_word_marks_every_page_word() {
    let mut page = Page::new();
    highlight(&mut page, 3, [1, 4], [1.0, 0.97, 0.45]);
    join(&mut page.lines[3], [3, 4]);

    let marks = marks_of(&[&page]);

    assert_eq!(marks.len(), 1);
    assert_eq!(marks[0].kind, MarkKind::Highlight);
    assert_eq!(only(&marks[0]), words(3, [1, 4]));
    assert_eq!(marks[0].outline.words.len(), 3);
}

#[test]
fn the_outline_is_on_the_frame_that_shows_the_most_marked_words() {
    let marked = || {
        let mut page = Page::new();
        underline(&mut page, 3, [3, 5], Stroke::PENCIL);
        page
    };
    let whole = marked();
    let mut partly = marked();
    for word in &mut partly.lines[3].words[4..=5] {
        word.page_words = None;
    }
    join(&mut partly.lines[3], [0, 3]);

    let marks = marks_of(&[&partly, &whole, &whole]);

    assert_eq!(marks.len(), 1);
    assert_eq!(only(&marks[0]), words(3, [3, 5]));
    assert_eq!(marks[0].outline.frame, 1);
    assert_eq!(marks[0].outline.words.len(), 3);
}

#[test]
fn a_span_holds_at_least_one_word_and_not_too_many() {
    assert_eq!(PageSpan::of(4..4), None);
    assert_eq!(PageSpan::of(0..9), None);
    assert_eq!(PageSpan::of(2..10).map(|span| span.words()), Some(2..10));
    assert_eq!(PageSpan::one(7).map(|span| span.words()), Some(7..8));
    assert_eq!(PageSpan::one(u32::MAX), None);
}

#[test]
fn a_span_that_reaches_past_the_page_is_refused() {
    let mut page = Page::new();
    page.lines[8].words[6].page_words = PageSpan::of(COUNT - 1..COUNT + 1);
    let picture = page.picture();
    let frame = Frame {
        picture: &picture,
        lines: &page.lines,
    };
    let all = PageWords {
        count: COUNT,
        furniture: &[],
    };

    let refused = find_marks(&[frame], &all).unwrap_err();

    assert_eq!(refused, CaptureError::PageWord { word: COUNT });
}

#[test]
fn a_frame_that_read_the_words_apart_is_believed_over_one_that_did_not() {
    let mut apart = Page::new();
    underline(&mut apart, 3, [1, 3], Stroke::PENCIL);
    let mut together = Page::new();
    underline(&mut together, 3, [1, 3], Stroke::PENCIL);
    join(&mut together.lines[3], [2, 4]);

    let marks = marks_of(&[&together, &apart, &together]);

    assert_eq!(marks.len(), 1);
    assert_eq!(only(&marks[0]), words(3, [1, 3]));
}

#[test]
fn a_word_that_one_frame_read_alone_does_not_follow_the_word_before_it() {
    let mut together = Page::new();
    underline(&mut together, 3, [1, 3], Stroke::PENCIL);
    join(&mut together.lines[3], [2, 3]);
    let mut apart = Page::new();
    underline(&mut apart, 3, [1, 2], Stroke::PENCIL);
    apart.lines[3].words[2].page_words = None;

    let marks = marks_of(&[&together, &apart]);

    assert_eq!(marks.len(), 1);
    assert_eq!(only(&marks[0]), words(3, [1, 2]));
}

#[test]
fn a_mark_never_ends_within_a_read_word() {
    for reach in 1..=48 {
        let mut page = Page::new();
        let [left, _] = page.span(3, [0, 1]);
        let (start, end) = page.columns(3, 2);
        let into = start + (end - start) * reach as f32 / 16.0;
        draw(&mut page, 3, [left, into], Stroke::PENCIL);
        join(&mut page.lines[3], [2, 4]);

        let ends: Vec<u32> = underlined(&page).iter().map(|mark| mark.end).collect();

        let inside = words(3, [3, 4]);
        assert!(
            !ends.iter().any(|end| inside.contains(end)),
            "{reach}: {ends:?}"
        );
    }
}
