CREATE TABLE videos (
    id BLOB NOT NULL PRIMARY KEY,
    tenant BLOB NOT NULL,
    learner BLOB NOT NULL,
    book BLOB NOT NULL REFERENCES books (id),
    hash BLOB NOT NULL,
    added INTEGER NOT NULL,
    stopped INTEGER NOT NULL DEFAULT 0,
    UNIQUE (tenant, learner, book, hash)
) STRICT;

CREATE TABLE video_pages (
    video BLOB NOT NULL REFERENCES videos (id),
    tenant BLOB NOT NULL,
    learner BLOB NOT NULL,
    number INTEGER NOT NULL,
    page INTEGER,
    state TEXT NOT NULL,
    PRIMARY KEY (video, number)
) STRICT;

CREATE TABLE marks (
    id BLOB NOT NULL PRIMARY KEY,
    tenant BLOB NOT NULL,
    learner BLOB NOT NULL,
    book BLOB NOT NULL REFERENCES books (id),
    video BLOB REFERENCES videos (id),
    number INTEGER,
    page INTEGER NOT NULL,
    kind TEXT NOT NULL,
    ranges TEXT NOT NULL,
    words TEXT NOT NULL,
    sure REAL NOT NULL,
    state TEXT NOT NULL
) STRICT;

CREATE INDEX marks_of_book ON marks (tenant, learner, book, page);
CREATE INDEX marks_of_video ON marks (video, number);

ALTER TABLE questions ADD COLUMN mark BLOB;
