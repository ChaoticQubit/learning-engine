use std::path::Path;
use std::sync::Arc;

use contract::Scope;
use gateway_store::{
    Book, FileStore, FilmedPage, LibraryStore, MarkStore, PageReading, Question, StudyStore,
    Unfilled,
};
use rusqlite::{Connection, params};
use store_sqlite::SqliteStore;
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
    assert_eq!(version_of(&file.path), 7);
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
    assert_keeps(&store, scope, question);
    assert_eq!(version_of(&file.path), 7);
}

const VERSION_3: &str = "CREATE TABLE files (
    tenant BLOB NOT NULL, learner BLOB NOT NULL, hash BLOB NOT NULL, bytes BLOB NOT NULL,
    PRIMARY KEY (tenant, learner, hash)) STRICT; PRAGMA user_version = 3;";

fn first_page(store: &SqliteStore, scope: Scope, book: &Book) -> String {
    let page = run(store.page(&scope, book.id, samples::page(0, "one").page));
    page.expect("the page").text
}

fn assert_keeps(store: &SqliteStore, scope: Scope, question: Question) {
    let kept = run(store.question(&scope, question.id)).expect("a read");
    assert_eq!(kept, Some(question));
}

/// Writes a book of one page as a file of version 3 and later holds it.
fn put_book(connection: &Connection, scope: Scope, book: &Book) {
    let owner = (
        scope.tenant.uuid().into_bytes(),
        scope.learner.uuid().into_bytes(),
    );
    let sql = "INSERT INTO books (id, tenant, learner, title, hash, added)
               VALUES (?1, ?2, ?3, 'book 1', ?4, 1)";
    let id = book.id.uuid().into_bytes();
    let values = params![id, owner.0, owner.1, book.hash.as_bytes()];
    connection.execute(sql, values).expect("the book");
    let sql = "INSERT INTO pages (book, tenant, learner, page, text)
               VALUES (?1, ?2, ?3, 0, 'one')";
    connection
        .execute(sql, params![id, owner.0, owner.1])
        .expect("the page");
}

#[test]
fn a_book_of_version_3_keeps_its_pages_and_waits_for_its_labels() {
    let file = file();
    let scope = samples::scope(1);
    let book = samples::book(1);
    made_by_version_1(&file.path, scope, &samples::question(1));
    let connection = raw(&file.path);
    connection.execute_batch(VERSION_2).unwrap();
    connection.execute_batch(VERSION_3).unwrap();
    put_book(&connection, scope, &book);
    drop(connection);

    let store = open(&file.path);

    assert_eq!(first_page(&store, scope, &book), "one");
    assert_eq!(run(store.labels(&scope, book.id)).unwrap(), [None]);
    let waiting = Unfilled {
        scope,
        book: book.id,
        labels: true,
        sections: true,
    };
    assert_eq!(run(store.unfilled()).unwrap(), [waiting]);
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
    assert_eq!(version_of(&file.path), 7);
}

const VERSION_4: &str = "ALTER TABLE pages ADD COLUMN label TEXT;
    ALTER TABLE books ADD COLUMN labels_read INTEGER NOT NULL DEFAULT 0;
    PRAGMA user_version = 4;";
const VERSION_5: &str = "ALTER TABLE answers ADD COLUMN ruling TEXT;
    ALTER TABLE answers ADD COLUMN reason TEXT;
    PRAGMA user_version = 5;";

#[test]
fn a_question_of_version_5_gets_the_place_of_its_first_quote() {
    let (file, scope, _) = version_2_file();
    let old = raw(&file.path);
    for step in [VERSION_3, VERSION_4, VERSION_5] {
        old.execute_batch(step).unwrap();
    }
    let book = samples::id(7);
    let quote = |page, start| {
        format!(r#"{{"text":"w","page":{page},"range":{{"start":{start},"end":99}},"boxes":[]}}"#)
    };
    let owner = (
        scope.tenant.uuid().into_bytes(),
        scope.learner.uuid().into_bytes(),
    );
    let both = format!("[{},{}]", quote(4, 9), quote(1, 0));
    for (number, quotes) in [(2_u8, both.as_str()), (3, "[]"), (4, "damaged")] {
        let sql = "INSERT INTO questions
            (id, tenant, learner, book, format, content, origin, quotes, state)
            VALUES (?1, ?2, ?3, ?4, 'sample', '{}', 'book', ?5, 'active')";
        let book = book.uuid().into_bytes();
        let values = params![[number; 16], owner.0, owner.1, book, quotes];
        old.execute(sql, values).unwrap();
    }
    drop(old);

    let store = open(&file.path);

    let places = run(store.question_places(&scope, book)).unwrap();
    let found: Vec<Option<(u32, u32)>> = places
        .iter()
        .map(|placed| placed.place.map(|at| (at.page.get(), at.character)))
        .collect();
    assert_eq!(found, [None, None, Some((4, 9))]);
    assert_eq!(version_of(&file.path), 7);
}

const VERSION_6: &str = include_str!("../../src/sections.sql");

/// A file of `version` 5 or 6 with a book, a page and a question of learner 1.
fn file_of_version(version: u32) -> (File, Scope, Question) {
    let (file, scope, question) = version_2_file();
    let old = raw(&file.path);
    for step in [VERSION_3, VERSION_4, VERSION_5] {
        old.execute_batch(step).expect("a step");
    }
    if version == 6 {
        old.execute_batch(VERSION_6).expect("the sections");
        old.execute_batch("PRAGMA user_version = 6;")
            .expect("the version");
    }
    put_book(&old, scope, &samples::book(1));
    assert_eq!(version_of(&file.path), version);
    (file, scope, question)
}

#[test]
fn a_file_of_version_5_or_6_keeps_its_data_and_becomes_version_7() {
    for version in [5, 6] {
        let (file, scope, question) = file_of_version(version);

        let store = open(&file.path);

        let book = samples::book(1);
        assert_eq!(
            run(store.books(&scope)).unwrap(),
            std::slice::from_ref(&book)
        );
        assert_eq!(first_page(&store, scope, &book), "one");
        assert_keeps(&store, scope, question);
        assert_eq!(version_of(&file.path), 7, "from {version}");
        let empty = "SELECT (SELECT count(*) FROM videos) + (SELECT count(*) FROM video_pages)
            + (SELECT count(*) FROM marks) + (SELECT count(mark) FROM questions)";
        let found: u32 = raw(&file.path)
            .query_row(empty, [], |row| row.get(0))
            .unwrap();
        assert_eq!(found, 0, "from {version}");
    }
}

#[test]
fn an_old_book_takes_a_video_and_its_marks_after_the_upgrade() {
    for version in [5, 6] {
        let (file, scope, _) = file_of_version(version);
        let book = samples::book(1).id;
        let video = samples::video(1, book);
        let found = samples::mark(1, &[(0, 3)]).expect("a mark");
        let reading = PageReading::Read {
            page: samples::page(0, "one").page,
            marks: vec![found.clone()],
            few_frames: false,
        };

        let store = open(&file.path);
        run(store.add_video(&scope, &video, &[])).unwrap();
        let filmed = FilmedPage::new(0, reading).expect("a page");
        run(store.keep_page(&scope, video.id, &filmed)).unwrap();
        drop(store);
        let store = open(&file.path);

        let marks = run(store.marks(&scope, book)).unwrap();
        let kept: Vec<_> = marks.into_iter().map(|mark| mark.found).collect();
        assert_eq!(kept, [found], "from {version}");
    }
}
