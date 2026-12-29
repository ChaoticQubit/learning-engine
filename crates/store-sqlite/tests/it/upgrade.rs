use std::path::Path;
use std::sync::Arc;

use contract::Scope;
use gateway_store::{FileStore, LibraryStore, Question, StudyStore};
use rusqlite::params;
use testkit::{run, samples};

use crate::{File, file, open, raw};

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

/// A file of version 2 with one question of learner 1.
fn version_2_file() -> (File, Scope, Question) {
    let file = file();
    let (scope, question) = (samples::scope(1), samples::question(1));
    made_by_version_1(&file.path, scope, &question);
    let script = raw(&file.path).execute_batch(VERSION_2);
    script.expect("the second step");
    (file, scope, question)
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
    assert_eq!(version_of(&file.path), 5);
}

#[test]
fn a_database_of_version_2_keeps_its_data_and_takes_a_file() {
    let (file, scope, question) = version_2_file();
    let (hash, bytes) = (samples::book(1).hash, Arc::<[u8]>::from(*b"%PDF"));

    let store = open(&file.path);
    run(store.put_file(&scope, &hash, Arc::clone(&bytes))).unwrap();
    drop(store);
    let store = open(&file.path);

    assert_eq!(run(store.file(&scope, &hash)).unwrap(), bytes);
    let kept = run(store.question(&scope, question.id)).unwrap();
    assert_eq!(kept, Some(question));
    assert_eq!(version_of(&file.path), 5);
}

const VERSION_3: &str = "CREATE TABLE files (
    tenant BLOB NOT NULL, learner BLOB NOT NULL, hash BLOB NOT NULL, bytes BLOB NOT NULL,
    PRIMARY KEY (tenant, learner, hash)) STRICT; PRAGMA user_version = 3;";

#[test]
fn a_book_of_version_3_keeps_its_pages_and_waits_for_its_labels() {
    let file = file();
    let scope = samples::scope(1);
    let book = samples::book(1);
    made_by_version_1(&file.path, scope, &samples::question(1));
    let connection = raw(&file.path);
    connection.execute_batch(VERSION_2).unwrap();
    connection.execute_batch(VERSION_3).unwrap();
    let owner = (
        scope.tenant.uuid().into_bytes(),
        scope.learner.uuid().into_bytes(),
    );
    let sql = "INSERT INTO books (id, tenant, learner, title, hash, added)
               VALUES (?1, ?2, ?3, 'book 1', ?4, 1)";
    let id = book.id.uuid().into_bytes();
    let values = params![id, owner.0, owner.1, book.hash.as_bytes()];
    connection.execute(sql, values).unwrap();
    let sql = "INSERT INTO pages (book, tenant, learner, page, text)
               VALUES (?1, ?2, ?3, 0, 'one')";
    connection
        .execute(sql, params![id, owner.0, owner.1])
        .unwrap();
    drop(connection);

    let store = open(&file.path);

    let page = run(store.page(&scope, book.id, samples::page(0, "one").page));
    assert_eq!(page.unwrap().text, "one");
    assert_eq!(run(store.labels(&scope, book.id)).unwrap(), [None]);
    assert_eq!(run(store.unlabelled()).unwrap(), [(scope, book.id)]);
}

#[test]
fn an_answer_of_version_3_is_read_as_one_no_model_wrote() {
    let (file, scope, question) = version_2_file();
    let old = raw(&file.path);
    old.execute_batch(VERSION_3).unwrap();
    let answer = samples::answer(1, question.id);
    let sql = "INSERT INTO answers
        (id, tenant, learner, question, concept, reply, grade, grader, taken_ms, at)
        VALUES (?1, ?2, ?3, ?4, NULL, ?5, 'good', 'exact', ?6, ?7)";
    let values = params![
        answer.id.uuid().into_bytes(),
        scope.tenant.uuid().into_bytes(),
        scope.learner.uuid().into_bytes(),
        question.id.uuid().into_bytes(),
        answer.reply,
        answer.taken_ms,
        answer.at.as_millis(),
    ];
    old.execute(sql, values).unwrap();
    drop(old);

    let store = open(&file.path);

    assert_eq!(run(store.answers(&scope, question.id)).unwrap(), [answer]);
    assert_eq!(version_of(&file.path), 5);
}
