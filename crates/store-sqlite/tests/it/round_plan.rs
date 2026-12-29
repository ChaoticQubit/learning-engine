use store_sqlite::PICKED;

use crate::{file, open, plan};

#[test]
fn a_round_searches_the_index_of_places_and_reads_no_other_question() {
    let file = file();
    drop(open(&file.path));

    let found = plan(&file.path, &format!("{PICKED} SELECT count(*) FROM picked"));

    let by_place = "(tenant=? AND learner=? AND book=? AND (quote_page,quote_start)>(?,?) \
                    AND (quote_page,quote_start)<(?,?))";
    assert!(found.contains(by_place), "{found}");
    assert!(!found.contains("SCAN q\n"), "{found}");
}
