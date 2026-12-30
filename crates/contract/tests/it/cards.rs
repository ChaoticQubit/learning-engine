use contract::{
    Card, CardError, Cell, Column, Day, Filter, Label, MOST_COLUMNS, MOST_FILTERS, MOST_ROWS,
    MOST_SPLITS, Measure, Period, RowCount, RowCountError, Shape, Table, TableError, Top, Topic,
    Unit,
};
use pinned::{A, pinned, read, refusal, uuid};

fn label(name: &str) -> Label {
    Label::new(name).expect("a fair label")
}

fn day() -> Day {
    Day::new(2026, 1, 2).expect("a day")
}

fn topic() -> Topic {
    Topic {
        kind: label("book"),
        id: uuid(A),
    }
}

#[test]
fn a_measure_is_pinned_with_every_unit_and_shape() {
    let measure = Measure {
        id: label("time"),
        unit: Unit::Milliseconds,
        splits: vec![label("day")],
        shapes: vec![
            Shape::Figure,
            Shape::Bars,
            Shape::Line,
            Shape::Ring,
            Shape::HeatMap,
            Shape::Table,
        ],
    };
    let shapes = r#"["figure","bars","line","ring","heat-map","table"]"#;
    let json =
        format!(r#"{{"id":"time","unit":"milliseconds","splits":["day"],"shapes":{shapes}}}"#);
    pinned(measure, &json);
    pinned(Unit::Count, r#""count""#);
    pinned(Unit::Share, r#""share""#);
}

#[test]
fn a_unit_or_shape_of_a_newer_engine_leaves_the_rest_readable() {
    let json = r#"{"id":"pace","unit":"pages","splits":[],"shapes":["sankey","bars"],"new":1}"#;
    let measure: Measure = read(json);
    assert_eq!(measure.id, label("pace"));
    assert_eq!(measure.unit, Unit::Unknown);
    assert_eq!(measure.shapes, [Shape::Unknown, Shape::Bars]);
    let json = r#"{"columns":[{"name":"pace","unit":"pages"}],"rows":[[{"number":3}]],"found":1}"#;
    let table: Table = read(json);
    assert_eq!(table.columns()[0].unit, Some(Unit::Unknown));
    assert_eq!(table.rows(), [[Cell::Number(3)]]);
}

fn card(splits: usize, filters: usize) -> Result<Card, CardError> {
    let period = Period::new(day(), day()).expect("one day");
    let splits = vec![label("hour"); splits];
    let pressed = Filter::new(label("book"), Cell::Topic(topic()));
    let filters = vec![pressed; filters];
    Card::new(label("time"), splits, period, filters)
}

#[test]
fn a_card_is_pinned() {
    let period = Period::new(day(), day()).expect("one day");
    let filters = vec![
        Filter::new(label("book"), Cell::Topic(topic())),
        Filter::new(label("practice"), Cell::Label(label("test"))),
    ];
    let splits = vec![label("weekday"), label("hour")];
    let made = Card::new(label("time"), splits.clone(), period, filters.clone()).expect("fair");
    assert_eq!(
        (made.measure(), made.splits(), made.period(), made.filters()),
        (&label("time"), &splits[..], period, &filters[..])
    );
    let json = format!(
        concat!(
            r#"{{"measure":"time","splits":["weekday","hour"],"#,
            r#""period":{{"first":"2026-01-02","last":"2026-01-02"}},"#,
            r#""filters":[{{"split":"book","value":{{"topic":{{"kind":"book","id":"{A}"}}}}}},"#,
            r#"{{"split":"practice","value":{{"label":"test"}}}}]}}"#,
        ),
        A = A
    );
    pinned(made, &json);
}

#[test]
fn a_card_has_at_most_two_splits_and_eight_filters() {
    assert_eq!((MOST_SPLITS, MOST_FILTERS), (2, 8));
    card(0, 0).expect("no split, no filter");
    card(2, 8).expect("the most of both");
    assert_eq!(card(3, 0), Err(CardError::TooManySplits));
    assert_eq!(card(0, 9), Err(CardError::TooManyFilters));
    let period = r#""period":{"first":"2026-01-02","last":"2026-01-02"}"#;
    let splits = r#"["a","b","c"]"#;
    let json = format!(r#"{{"measure":"time","splits":{splits},{period},"filters":[]}}"#);
    assert!(refusal::<Card>(&json).contains("2 splits"));
    let filters = [r#"{"split":"a","value":"nothing"}"#; 9].join(",");
    let json = format!(r#"{{"measure":"time","splits":[],{period},"filters":[{filters}]}}"#);
    assert!(refusal::<Card>(&json).contains("8 filters"));
    let json = format!(r#"{{"measure":"time","splits":[],{period},"filters":[],"more":1}}"#);
    refusal::<Card>(&json);
}

fn column(unit: Option<Unit>) -> Column {
    Column {
        name: label("day"),
        unit,
    }
}

fn table(columns: usize, rows: usize, width: usize) -> Result<Table, TableError> {
    let rows = vec![vec![Cell::Nothing; width]; rows];
    Table::new(vec![column(None); columns], rows)
}

#[test]
fn a_table_is_pinned_with_every_cell() {
    let columns = vec![column(None), column(Some(Unit::Share))];
    let rows = vec![
        vec![Cell::Label(label("right")), Cell::Number(-10_000)],
        vec![Cell::Topic(topic()), Cell::Nothing],
        vec![Cell::Day(day()), Cell::Number(i64::MAX)],
    ];
    let made = Table::new(columns.clone(), rows.clone()).expect("fair");
    assert_eq!((made.columns(), made.rows()), (&columns[..], &rows[..]));
    let json = format!(
        concat!(
            r#"{{"columns":[{{"name":"day","unit":null}},{{"name":"day","unit":"share"}}],"#,
            r#""rows":[[{{"label":"right"}},{{"number":-10000}}],"#,
            r#"[{{"topic":{{"kind":"book","id":"{A}"}}}},"nothing"],"#,
            r#"[{{"day":"2026-01-02"}},{{"number":9223372036854775807}}]],"found":3}}"#,
        ),
        A = A
    );
    pinned(made, &json);
}

#[test]
fn a_table_has_at_most_1200_rows_and_8_columns() {
    assert_eq!((MOST_ROWS, MOST_COLUMNS), (1200, 8));
    table(8, 1200, 8).expect("the most of both");
    table(1, 0, 1).expect("no row");
    assert_eq!(table(9, 0, 9), Err(TableError::TooManyColumns));
    assert_eq!(table(1, 1201, 1), Err(TableError::TooManyRows));
    let columns = [r#"{"name":"a","unit":null}"#; 9].join(",");
    let json = format!(r#"{{"columns":[{columns}],"rows":[],"found":0}}"#);
    assert!(refusal::<Table>(&json).contains("8 columns"));
}

#[test]
fn every_row_is_as_wide_as_the_columns() {
    assert_eq!(table(2, 1, 1), Err(TableError::Ragged));
    assert_eq!(table(2, 1, 3), Err(TableError::Ragged));
    let uneven = vec![vec![Cell::Nothing], Vec::new()];
    assert_eq!(
        Table::new(vec![column(None)], uneven),
        Err(TableError::Ragged)
    );
    let json = r#"{"columns":[{"name":"a","unit":null}],"rows":[[]],"found":1}"#;
    assert!(refusal::<Table>(json).contains("as wide"));
}

fn few(rows: usize) -> RowCount {
    RowCount::new(rows).expect("a fair count")
}

#[test]
fn a_card_can_ask_for_its_most_or_its_last_rows() {
    let period = Period::new(day(), day()).expect("one day");
    let plain = Card::new(label("time"), Vec::new(), period, Vec::new()).expect("fair");
    assert_eq!(plain.top(), None);
    let start = concat!(
        r#"{"measure":"time","splits":[],"#,
        r#""period":{"first":"2026-01-02","last":"2026-01-02"},"filters":[]"#,
    );
    pinned(plain.clone(), &format!("{start}}}"));
    for (top, json) in [
        (Top::Most(few(5)), r#"{"most":5}"#),
        (Top::Last(few(1200)), r#"{"last":1200}"#),
    ] {
        let asked = plain.clone().with_top(top);
        assert_eq!(asked.top(), Some(top));
        pinned(asked, &format!(r#"{start},"top":{json}}}"#));
    }
}

#[test]
fn a_count_of_top_rows_is_1_to_the_most_rows_of_a_table() {
    assert_eq!(RowCount::new(0), Err(RowCountError));
    assert_eq!(RowCount::new(MOST_ROWS + 1), Err(RowCountError));
    assert_eq!(few(MOST_ROWS).get(), MOST_ROWS);
    for top in [
        r#"{"most":0}"#,
        r#"{"last":1201}"#,
        r#"{"most":1,"last":1}"#,
        "{}",
    ] {
        refusal::<Top>(top);
    }
}

#[test]
fn a_table_says_how_many_rows_there_were_in_all() {
    let whole = table(1, 3, 1).expect("fair");
    assert_eq!(whole.found(), 3);
    assert_eq!(whole.clone().out_of(5000).expect("more").found(), 5000);
    assert_eq!(whole.out_of(2), Err(TableError::FoundTooFew));
    let json = r#"{"columns":[{"name":"a","unit":null}],"rows":[["nothing"]],"found":0}"#;
    assert!(refusal::<Table>(json).contains("fewer rows"));
}

#[test]
fn a_filter_names_a_split_and_the_value_of_one_of_its_rows() {
    for (split, value, json) in [
        ("weekday", Cell::Number(2), r#"{"number":2}"#),
        ("day", Cell::Day(day()), r#"{"day":"2026-01-02"}"#),
        ("chapter", Cell::Nothing, r#""nothing""#),
    ] {
        let json = format!(r#"{{"split":"{split}","value":{json}}}"#);
        pinned(Filter::new(label(split), value), &json);
    }
    refusal::<Filter>(r#"{"split":"hour","value":{"hour":2}}"#);
    refusal::<Filter>(r#"{"split":"hour","value":"nothing","more":1}"#);
}
