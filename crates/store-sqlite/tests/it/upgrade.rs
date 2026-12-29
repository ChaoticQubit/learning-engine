use std::path::Path;

use contract::Scope;
use gateway_store::{Question, StudyStore};
use rusqlite::params;
use testkit::{run, samples};

use crate::{file, open, raw};

const VERSION_1: &str = include_str!("../../src/schema.sql");

fn made_by_version_1(path: &Path, scope: Scope, question: &Question) {
    let connection = raw(path);
    connection
        .execute_batch(VERSION_1)
        .expect("the first tables");
    connection
        .execute_batch("PRAGMA application_id = 0x5B7A19C4; PRAGMA user_version = 1;")
        .expect("the stamp of version 1");
    let sql = "INSERT INTO questions
        (id, tenant, learner, book, format, content, origin, quotes, state)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'book', '[]', 'active')";
    let values = params![
        question.id.uuid().into_bytes(),
        scope.tenant.uuid().into_bytes(),
        scope.learner.uuid().into_bytes(),
        question.book.map(|book| book.uuid().into_bytes()),
        question.format,
        question.content,
    ];
    assert_eq!(
        connection
            .execute(sql, values)
            .expect("the question is saved"),
        1
    );
}

fn version_of(path: &Path) -> u32 {
    raw(path)
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("the version")
}

#[test]
fn a_database_of_version_1_opens_and_keeps_its_questions() {
    let file = file();
    let scope = samples::scope(1);
    let book = samples::id(7);
    let question = Question {
        book: Some(book),
        ..samples::question(1)
    };
    made_by_version_1(&file.path, scope, &question);

    let store = open(&file.path);

    assert_eq!(run(store.questions(&scope, book)).unwrap(), [question]);
    assert_eq!(version_of(&file.path), 2);
}
