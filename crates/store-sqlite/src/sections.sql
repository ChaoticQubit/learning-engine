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
