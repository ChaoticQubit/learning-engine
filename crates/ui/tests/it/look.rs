use std::collections::HashMap;

use contract::{Mark, MarkState, PageIndex};
use ui::{Looked, going, make_questions, not_sure_left, of_pages};

use crate::fake::{Fake, run};
use crate::marks::{book, mark};

fn unsure(id: u128) -> Mark {
    let mut one = mark(id);
    one.found.sure = 0.2.try_into().expect("sure");
    one
}

fn on_page(id: u128, page: u32) -> Mark {
    let mut one = mark(id);
    one.page = PageIndex::new(page);
    one
}

#[test]
fn unsure_marks_stand_apart_and_the_others_by_page() {
    let marks = [on_page(1, 9), unsure(2), on_page(3, 2), on_page(4, 9)];
    let Looked { unsure, pages } = of_pages(&marks);
    assert_eq!(unsure, [marks[1].clone()]);
    let found: Vec<(u32, usize)> = pages
        .iter()
        .map(|(page, marks)| (page.get(), marks.len()))
        .collect();
    assert_eq!(found, [(2, 1), (9, 2)]);
}

#[test]
fn sure_marks_go_unless_left_out_and_unsure_ones_only_when_kept() {
    let mut kept = mark(1);
    kept.state = MarkState::Kept;
    let marks = [kept, mark(2), mark(3), unsure(4), unsure(5)];
    let mut said = HashMap::new();
    said.insert(marks[2].found.id, MarkState::Removed);
    said.insert(marks[4].found.id, MarkState::Kept);
    let ids: Vec<_> = going(&marks, &said)
        .iter()
        .map(|one| one.found.id)
        .collect();
    let wanted = [marks[0].found.id, marks[1].found.id, marks[4].found.id];
    assert_eq!(ids, wanted);
    assert_eq!(not_sure_left(&marks, &said), 1);
}

#[test]
fn making_the_questions_keeps_the_sure_marks_one_by_one_and_leaves_the_unsure() {
    let fake = Fake::default();
    let marks = [mark(1), unsure(2), mark(3)];
    let asked = run(make_questions(&fake, book(), &marks, &HashMap::new()));
    assert_eq!(asked, Ok(()));
    let log = fake.videos.borrow().log.clone();
    let keep = |id: u128| format!("keep {id}");
    assert_eq!(log, [keep(1), keep(3), "write".to_owned()]);
}
