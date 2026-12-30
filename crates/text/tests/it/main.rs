mod cleaning;
mod matching;
mod rule;
mod sentences;
mod spelled;
mod standing;

use text::{Closeness, Phrase};

fn check(table: &[(&str, &str, Closeness)]) {
    for &(expected, typed, closeness) in table {
        let found = Phrase::new(expected).compare(&Phrase::new(typed));
        assert_eq!(found, closeness, "expected {expected:?}, typed {typed:?}");
    }
}
