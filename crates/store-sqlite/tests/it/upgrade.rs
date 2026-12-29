use std::path::Path;
use std::sync::Arc;

use contract::Scope;
use gateway_store::{FileStore, Question, StudyStore};
use rusqlite::params;
use testkit::{run, samples};

use crate::{file, open, raw};

const VERSION_1: &str = include_str!("../../src/schema.sql");

const VERSION_2: &str = "CREATE INDEX questions_of_book
    ON questions (tenant, learner, book, id); PRAGMA user_version = 2;";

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
    assert_eq!(version_of(&file.path), 3);
}

#[test]
fn a_database_of_version_2_keeps_its_data_and_takes_a_file() {
    let file = file();
    let scope = samples::scope(1);
    let question = samples::question(1);
    made_by_version_1(&file.path, scope, &question);
    raw(&file.path).execute_batch(VERSION_2).unwrap();
    let (hash, bytes) = (samples::book(1).hash, Arc::<[u8]>::from(*b"%PDF"));

    let store = open(&file.path);
    run(store.put_file(&scope, &hash, Arc::clone(&bytes))).unwrap();
    drop(store);
    let store = open(&file.path);

    assert_eq!(run(store.file(&scope, &hash)).unwrap(), bytes);
    let kept = run(store.question(&scope, question.id)).unwrap();
    assert_eq!(kept, Some(question));
    assert_eq!(version_of(&file.path), 3);
}
