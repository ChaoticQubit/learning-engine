mod round_plan;
mod upgrade;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Barrier};
use std::thread;

use contract::{CharRange, Grade, JobId, Memory, PageIndex, Quote, Rect, Timestamp};
use gateway_store::{
    FileStore, JobState, JobStore, LibraryStore, Question, QuestionState, Store, StoreError,
    StudyStore, Wanted,
};
use rusqlite::{Connection, params};
use serde::Serialize;
use store_sqlite::{
    DUE_NEW, DUE_REMEMBERED, EXPIRE, KEY_BUSY, OF_BOOK, Settings, SqliteStore, TAKE_NEXT,
};
use tempfile::{TempDir, tempdir};
use testkit::{check_store, run, samples};

const MARKER: &str = "private-words";

struct File {
    path: PathBuf,
    _folder: TempDir,
}

fn file() -> File {
    let folder = tempdir().expect("a temporary folder");
    File {
        path: folder.path().join("study.db"),
        _folder: folder,
    }
}

fn open(path: &Path) -> SqliteStore {
    patient(|| SqliteStore::open(path)).expect("the store opens")
}

/// Asks again while the store is unavailable, as its callers do. On a slow
/// disk the lock of the file can take longer than one call waits.
fn patient<T>(mut ask: impl FnMut() -> Result<T, StoreError>) -> Result<T, StoreError> {
    for _ in 0..1000 {
        match ask() {
            Err(StoreError::Unavailable(_)) => {}
            done => return done,
        }
    }
    ask()
}

fn refusal(path: &Path) -> StoreError {
    SqliteStore::open(path).err().expect("the store refuses")
}

fn raw(path: &Path) -> Connection {
    Connection::open(path).expect("SQLite opens the file")
}

fn at(millis: i64) -> Timestamp {
    Timestamp::from_millis(millis)
}

fn events() -> Wanted {
    Wanted {
        events: true,
        kinds: Vec::new(),
    }
}

fn take(store: &SqliteStore, now: i64, until: i64) -> Option<gateway_store::Taken> {
    patient(|| run(store.take(&events(), at(now), at(until)))).expect("take works")
}

fn add_jobs(store: &SqliteStore, numbers: impl IntoIterator<Item = u128>) {
    let jobs: Vec<_> = numbers.into_iter().map(samples::job).collect();
    run(store.add_jobs(&samples::scope(1), &jobs)).expect("the jobs are saved");
}

fn state_of(store: &SqliteStore, id: JobId) -> JobState {
    let jobs = run(store.jobs(&samples::scope(1))).expect("the job is listed");
    jobs.iter()
        .find(|job| job.id == id)
        .expect("the job is listed")
        .state
}

#[test]
fn passes_the_shared_store_cases() {
    let mut files = Vec::new();
    let passed = run(check_store(async || {
        let file = file();
        let store: Arc<dyn Store> = Arc::new(open(&file.path));
        files.push(file);
        store
    }));
    passed.unwrap();
}

#[test]
fn keeps_books_answers_and_memory_when_opened_again() {
    let file = file();
    let scope = samples::scope(1);
    let book = samples::book(1);
    let question = samples::question(2);
    let answer = samples::answer(3, question.id);
    let memory = Memory::new(0.1 + 0.2, 5.0, at(9)).unwrap();
    let store = open(&file.path);
    run(store.add_book(&scope, &book, &[samples::page(0, "a\0b")], &[])).unwrap();
    run(store.add_questions(&scope, std::slice::from_ref(&question), &[])).unwrap();
    run(store.record_answer(&scope, &answer, Some(memory))).unwrap();
    drop(store);

    let store = open(&file.path);
    assert_eq!(
        run(store.books(&scope)).unwrap(),
        std::slice::from_ref(&book)
    );
    let page = run(store.page(&scope, book.id, PageIndex::new(0))).unwrap();
    assert_eq!(page.text, "a\0b");
    assert_eq!(run(store.answers(&scope, question.id)).unwrap(), [answer]);
    assert_eq!(
        run(store.memory(&scope, question.id)).unwrap(),
        Some(memory)
    );
}

#[test]
fn keeps_claims_when_opened_again() {
    let file = file();
    let store = open(&file.path);
    add_jobs(&store, [1, 2, 3]);
    let live = take(&store, 0, 1000).unwrap();
    let lost = take(&store, 0, 10).unwrap();
    let expiring = take(&store, 0, 500).unwrap();
    let again = take(&store, 10, 1000).unwrap();
    assert_eq!(again.job.id, lost.job.id);
    drop(store);

    let store = open(&file.path);
    run(store.finish(live.claim, &[])).unwrap();
    assert_eq!(state_of(&store, live.job.id), JobState::Done);
    let finished = run(store.finish(lost.claim, &[]));
    assert_eq!(finished, Err(StoreError::ClaimLost));
    let taken = take(&store, 500, 900).unwrap();
    assert_eq!(taken.job.id, expiring.job.id);
    assert_eq!(taken.job.attempts, 2);
}

fn opened_at_once(path: &Path, count: usize) -> Vec<SqliteStore> {
    let start = Barrier::new(count);
    let together = || {
        start.wait();
        open(path)
    };
    thread::scope(|scope| {
        let openers: Vec<_> = (0..count).map(|_| scope.spawn(together)).collect();
        let stores = openers.into_iter().map(|one| one.join());
        stores.map(|store| store.expect("no panic")).collect()
    })
}

#[test]
fn takes_each_job_once_through_two_stores_opened_at_once() {
    for _ in 0..30 {
        let file = file();
        let stores = opened_at_once(&file.path, 4);
        add_jobs(&stores[0], 1..=20);
        let mut taken: Vec<_> = thread::scope(|scope| {
            let takers: Vec<_> = stores
                .iter()
                .flat_map(|store| [store, store])
                .map(|store| scope.spawn(|| drained(store)))
                .collect();
            takers
                .into_iter()
                .flat_map(|one| one.join().unwrap())
                .collect()
        });
        taken.sort();
        let want: Vec<JobId> = (1..=20).map(samples::id).collect();
        assert_eq!(taken, want);
    }
}

fn drained(store: &SqliteStore) -> Vec<JobId> {
    std::iter::from_fn(|| take(store, 0, 1000).map(|taken| taken.job.id)).collect()
}

#[test]
fn leaves_a_file_of_a_newer_version_byte_for_byte() {
    for mode in ["delete", "wal"] {
        let file = file();
        drop(open(&file.path));
        let newer = raw(&file.path);
        let script = format!(
            "PRAGMA journal_mode = {mode}; CREATE TABLE later(x); PRAGMA user_version = 7;"
        );
        newer.execute_batch(&script).unwrap();
        drop(newer);
        let before = fs::read(&file.path).unwrap();
        let too_new = StoreError::TooNew { found: 7, known: 6 };
        assert_eq!(refusal(&file.path), too_new);
        assert_eq!(fs::read(&file.path).unwrap(), before, "{mode}");
    }
}

#[test]
fn leaves_the_log_a_newer_app_did_not_copy_into_its_file() {
    let (live, crashed) = (file(), file());
    drop(open(&live.path));
    let newer = raw(&live.path);
    let script = "PRAGMA journal_mode = wal; CREATE TABLE later(x); PRAGMA user_version = 7;";
    newer.execute_batch(script).unwrap();
    let log = |path: &Path| path.with_extension("db-wal");
    fs::copy(&live.path, &crashed.path).unwrap();
    fs::copy(log(&live.path), log(&crashed.path)).unwrap();
    let read = |path: &Path| (fs::read(path).unwrap(), fs::read(log(path)).unwrap());
    let before = read(&crashed.path);
    let too_new = StoreError::TooNew { found: 7, known: 6 };
    assert_eq!(refusal(&crashed.path), too_new);
    assert_eq!(read(&crashed.path), before);
}

#[test]
fn refuses_a_file_that_is_no_database_and_a_missing_folder() {
    let file = file();
    let text = "not a database ".repeat(100);
    fs::write(&file.path, &text).unwrap();
    assert!(matches!(refusal(&file.path), StoreError::Corrupt(_)));
    assert_eq!(fs::read_to_string(&file.path).unwrap(), text);
    let nowhere = file.path.with_file_name("missing").join("study.db");
    assert!(matches!(refusal(&nowhere), StoreError::Unavailable(_)));
}

#[test]
fn leaves_the_database_of_another_program_byte_for_byte() {
    let theirs = [
        "CREATE TABLE theirs(x)",
        "CREATE TABLE theirs(x); PRAGMA user_version = 1",
        "CREATE TABLE theirs(x); PRAGMA user_version = 7",
        "PRAGMA application_id = 5",
    ];
    for script in theirs {
        let file = file();
        raw(&file.path).execute_batch(script).unwrap();
        let before = fs::read(&file.path).unwrap();
        let why = "the file belongs to another program".to_owned();
        assert_eq!(refusal(&file.path), StoreError::Unavailable(why));
        assert_eq!(fs::read(&file.path).unwrap(), before, "{script}");
    }
}

#[test]
fn runs_with_the_settings_that_keep_a_saved_answer() {
    let file = file();
    let want = Settings {
        busy_timeout_ms: 5000,
        journal_mode: "wal".to_owned(),
        synchronous: 2,
        fullfsync: true,
        foreign_keys: true,
    };
    assert_eq!(open(&file.path).settings().unwrap(), want);
}

#[test]
fn refuses_a_file_larger_than_sqlite_takes() {
    let file = file();
    let store = open(&file.path);
    let scope = samples::scope(1);
    let hash = samples::book(1).hash;
    let too_large: Arc<[u8]> = vec![0; 1_000_000_001].into();

    let refused = run(store.put_file(&scope, &hash, too_large));

    let why = "string or blob too big".to_owned();
    assert_eq!(refused, Err(StoreError::Unavailable(why)));
    assert_eq!(run(store.file(&scope, &hash)), Err(StoreError::NotFound));
}

fn plan(path: &Path, sql: &str) -> String {
    let connection = raw(path);
    let mut explain = connection
        .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
        .expect("a query plan");
    let nothing = vec![rusqlite::types::Null; explain.parameter_count()];
    let lines = explain
        .query_map(rusqlite::params_from_iter(nothing), |row| {
            row.get::<_, String>(3)
        })
        .expect("a query plan");
    lines
        .map(|line| line.expect("a query plan"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn searches_an_index_for_due_take_expiry_and_the_key_check() {
    let file = file();
    drop(open(&file.path));
    let wanted = [
        (DUE_REMEMBERED, "questions_due"),
        (DUE_NEW, "questions_due"),
        (OF_BOOK, "questions_of_book"),
        (TAKE_NEXT, "jobs_queued"),
        (EXPIRE, "jobs_running"),
        (KEY_BUSY, "jobs_key"),
    ];
    for (sql, index) in wanted {
        let found = plan(&file.path, sql);
        println!("{sql}\n{found}\n");
        assert!(found.contains(index), "{sql}: {found}");
        assert!(!found.contains("SCAN jobs"), "{sql}: {found}");
        assert!(!found.contains("SCAN questions"), "{sql}: {found}");
        assert!(!found.contains("TEMP B-TREE"), "{sql}: {found}");
    }
}

fn json_name(value: impl Serialize) -> String {
    let name = serde_json::to_value(value).expect("an enum name");
    name.as_str().expect("an enum name").to_owned()
}

fn column(path: &Path, sql: &str) -> String {
    raw(path)
        .query_row(sql, [], |row| row.get(0))
        .expect("one text value")
}

/// A new store that holds question 1 of learner 1.
fn with_a_question() -> (File, SqliteStore, Question) {
    let file = file();
    let store = open(&file.path);
    let question = samples::question(1);
    let asked = std::slice::from_ref(&question);
    run(store.add_questions(&samples::scope(1), asked, &[])).expect("the question is saved");
    (file, store, question)
}

#[test]
fn writes_each_state_as_its_json_name() {
    use QuestionState::{Active, Draft, Rejected, Suspended};
    let (file, store, question) = with_a_question();
    let scope = samples::scope(1);
    for state in [Draft, Active, Suspended, Rejected] {
        run(store.set_state(&scope, question.id, state)).unwrap();
        let saved = column(&file.path, "SELECT state FROM questions");
        assert_eq!(saved, json_name(state));
    }
    let saved = || column(&file.path, "SELECT state FROM jobs");
    add_jobs(&store, [1]);
    assert_eq!(saved(), json_name(JobState::Queued));
    for _ in 0..2 {
        let claim = take(&store, 0, 100).unwrap().claim;
        assert_eq!(saved(), json_name(JobState::Running));
        run(store.fail(claim, "broken", at(0))).unwrap();
        assert_eq!(saved(), json_name(JobState::Queued));
    }
    let claim = take(&store, 0, 100).unwrap().claim;
    run(store.fail(claim, "broken", at(0))).unwrap();
    assert_eq!(saved(), json_name(JobState::Failed));
    run(store.retry(&scope, claim.job)).unwrap();
    let claim = take(&store, 0, 100).unwrap().claim;
    run(store.finish(claim, &[])).unwrap();
    assert_eq!(saved(), json_name(JobState::Done));
}

#[test]
fn gives_back_every_corner_of_a_quote_as_saved() {
    let file = file();
    let store = open(&file.path);
    let scope = samples::scope(1);
    let boxes = (1..2000_u32)
        .map(|step| {
            let edge = f64::from(step) / 2000.0 / 3.0;
            Rect::new(edge, edge / 7.0, edge + 0.1, edge + 0.2).unwrap()
        })
        .collect();
    let quote = Quote {
        text: "words".to_owned(),
        page: PageIndex::new(0),
        range: CharRange::new(0, 5).unwrap(),
        boxes,
    };
    let question = Question {
        quotes: vec![quote],
        ..samples::question(1)
    };
    let asked = std::slice::from_ref(&question);
    run(store.add_questions(&scope, asked, &[])).unwrap();
    run(store.add_questions(&scope, asked, &[])).unwrap();
    let saved = run(store.question(&scope, question.id)).unwrap();
    assert_eq!(saved, Some(question));
}

fn corrupt<T: std::fmt::Debug>(got: Result<T, StoreError>) {
    let error = got.expect_err("a refusal");
    assert!(matches!(error, StoreError::Corrupt(_)), "{error:?}");
    assert!(!error.to_string().contains(MARKER), "{error}");
}

#[test]
fn reports_a_damaged_row_without_its_content() {
    let file = file();
    let store = open(&file.path);
    let scope = samples::scope(1);
    let question = Question {
        content: MARKER.to_owned(),
        ..samples::question(1)
    };
    let id = question.id;
    run(store.add_questions(&scope, &[question], &[])).unwrap();
    let answer = samples::answer(2, id);
    run(store.record_answer(&scope, &answer, None)).unwrap();
    add_jobs(&store, [1]);
    let damage = raw(&file.path);
    let quoted = format!("{{\"{MARKER}\":1}}");
    damage
        .execute("UPDATE questions SET quotes = ?1", params![quoted])
        .unwrap();
    damage
        .execute("UPDATE answers SET grade = ?1", params![MARKER])
        .unwrap();
    damage
        .execute("UPDATE jobs SET work = ?1", params![quoted])
        .unwrap();
    corrupt(run(store.question(&scope, id)));
    corrupt(run(store.answers(&scope, id)));
    corrupt(run(store.jobs(&scope)));
}

#[test]
fn sets_damaged_jobs_aside_and_takes_the_next() {
    let file = file();
    let store = open(&file.path);
    add_jobs(&store, [1, 2, 3]);
    let damage = "UPDATE jobs SET work = ?1 WHERE key IN ('key 1', 'key 2')";
    raw(&file.path).execute(damage, [MARKER]).unwrap();

    let taken = take(&store, 0, 100).unwrap();

    assert_eq!(taken.job.id, samples::id(3));
    assert_eq!(take(&store, 100, 200).unwrap().job.id, samples::id(3));
    let aside = "SELECT group_concat(state || ': ' || error, ', ') FROM jobs WHERE key <> 'key 3'";
    let why = "failed: work does not parse";
    assert_eq!(column(&file.path, aside), format!("{why}, {why}"));
}

#[test]
fn leaves_nothing_of_a_write_that_fails_half_way() {
    let file = file();
    let store = open(&file.path);
    let scope = samples::scope(1);
    let refuse = "CREATE TRIGGER refuse BEFORE INSERT ON jobs
                  BEGIN SELECT RAISE(ABORT, 'the disk is full'); END";
    raw(&file.path).execute_batch(refuse).unwrap();
    let book = samples::book(1);
    let pages = [samples::page(0, "one")];
    let added = run(store.add_book(&scope, &book, &pages, &[samples::job(1)]));
    let why = StoreError::Unavailable("the disk is full".to_owned());
    assert_eq!(added, Err(why));
    assert_eq!(run(store.books(&scope)).unwrap(), []);
    raw(&file.path)
        .execute_batch("DROP TRIGGER refuse")
        .unwrap();
    run(store.add_book(&scope, &book, &pages, &[])).unwrap();
    assert_eq!(run(store.books(&scope)).unwrap(), [book]);
}

#[test]
fn stores_the_grade_of_an_answer_as_its_json_name() {
    let (file, store, question) = with_a_question();
    let answer = samples::answer(2, question.id);
    run(store.record_answer(&samples::scope(1), &answer, None)).unwrap();
    let saved = column(&file.path, "SELECT grade FROM answers");
    assert_eq!(saved, json_name(Grade::Good));
}

#[test]
fn holds_a_key_once_even_against_a_row_written_around_the_store() {
    let file = file();
    let store = open(&file.path);
    add_jobs(&store, [1]);
    let twin = "INSERT INTO jobs SELECT zeroblob(16), tenant, learner, key, kind, work,
                ready, state, attempts, progress, error, turn, until, ended FROM jobs";
    let refused = raw(&file.path).execute(twin, []);
    let why = refused.expect_err("a second queued job of the key");
    assert!(why.to_string().contains("UNIQUE"), "{why}");
}
