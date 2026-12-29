CREATE TABLE books (
    id BLOB NOT NULL PRIMARY KEY,
    tenant BLOB NOT NULL,
    learner BLOB NOT NULL,
    title TEXT NOT NULL,
    hash BLOB NOT NULL,
    added INTEGER NOT NULL,
    UNIQUE (tenant, learner, hash)
) STRICT;

CREATE TABLE pages (
    book BLOB NOT NULL REFERENCES books (id),
    tenant BLOB NOT NULL,
    learner BLOB NOT NULL,
    page INTEGER NOT NULL,
    text TEXT NOT NULL,
    PRIMARY KEY (book, page)
) STRICT;

CREATE TABLE questions (
    id BLOB NOT NULL PRIMARY KEY,
    tenant BLOB NOT NULL,
    learner BLOB NOT NULL,
    book BLOB,
    format TEXT NOT NULL,
    content TEXT NOT NULL,
    origin TEXT NOT NULL,
    quotes TEXT NOT NULL,
    state TEXT NOT NULL,
    stability REAL,
    difficulty REAL,
    due INTEGER
) STRICT;

CREATE INDEX questions_due ON questions (tenant, learner, due, id)
WHERE state = 'active';

CREATE TABLE answers (
    id BLOB NOT NULL PRIMARY KEY,
    tenant BLOB NOT NULL,
    learner BLOB NOT NULL,
    question BLOB NOT NULL REFERENCES questions (id),
    concept BLOB,
    reply TEXT NOT NULL,
    grade TEXT NOT NULL,
    grader TEXT NOT NULL,
    taken_ms INTEGER NOT NULL,
    at INTEGER NOT NULL
) STRICT;

CREATE INDEX answers_of_question ON answers (tenant, learner, question, at, id);

CREATE TABLE jobs (
    id BLOB NOT NULL PRIMARY KEY,
    tenant BLOB NOT NULL,
    learner BLOB NOT NULL,
    key TEXT NOT NULL,
    kind TEXT NOT NULL,
    work TEXT NOT NULL,
    ready INTEGER NOT NULL,
    state TEXT NOT NULL,
    attempts INTEGER NOT NULL,
    progress TEXT,
    error TEXT,
    turn INTEGER NOT NULL,
    until INTEGER NOT NULL,
    ended TEXT
) STRICT;

CREATE INDEX jobs_queued ON jobs (ready, id) WHERE state = 'queued';

CREATE INDEX jobs_running ON jobs (until) WHERE state = 'running';

CREATE UNIQUE INDEX jobs_key ON jobs (tenant, learner, key)
WHERE state IN ('queued', 'running');

CREATE INDEX jobs_of_learner ON jobs (tenant, learner, ready, id);
