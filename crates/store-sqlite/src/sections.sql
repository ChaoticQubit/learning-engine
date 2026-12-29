ALTER TABLE questions ADD COLUMN quote_page INTEGER;
ALTER TABLE questions ADD COLUMN quote_start INTEGER;
UPDATE questions SET
    quote_page = json_extract(quotes, '$[0].page'),
    quote_start = json_extract(quotes, '$[0].range.start')
WHERE CASE WHEN json_valid(quotes) THEN
    json_type(quotes, '$[0].page') = 'integer'
    AND json_type(quotes, '$[0].range.start') = 'integer'
END;
CREATE INDEX questions_by_place ON questions (tenant, learner, book, quote_page, quote_start);
ALTER TABLE books ADD COLUMN outline_read INTEGER NOT NULL DEFAULT 0;
CREATE TABLE sections (
    tenant BLOB NOT NULL,
    learner BLOB NOT NULL,
    book BLOB NOT NULL,
    number INTEGER NOT NULL,
    title TEXT NOT NULL,
    level INTEGER NOT NULL,
    role TEXT NOT NULL,
    start_page INTEGER NOT NULL,
    start_character INTEGER NOT NULL,
    PRIMARY KEY (tenant, learner, book, number)
) STRICT;
