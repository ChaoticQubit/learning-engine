use contract::CharRange;
use feature_drafts::surroundings;

const PAGE: &str =
    "Men walk. Dogs bark. Habit is the fly-wheel of society. Cats sleep. Birds sing.";

fn range(of: &str) -> CharRange {
    let start = u32::try_from(PAGE.find(of).expect("on the page")).expect("short");
    let length = u32::try_from(of.len()).expect("short");
    CharRange::new(start, start + length).expect("not empty")
}

#[test]
fn a_mark_is_surrounded_by_its_sentences_and_the_rest() {
    let found = surroundings(PAGE, range("fly-wheel")).expect("a sentence");
    assert_eq!(found.sentences, range("Habit is the fly-wheel of society."));
    assert_eq!(found.before, "Men walk. Dogs bark.");
    assert_eq!(found.after, "Cats sleep. Birds sing.");
}

/// How many characters stand around a mark in the middle of a long page.
fn lengths_around(before: &str, after: &str) -> (usize, usize) {
    let before = before.repeat(200);
    let page = format!("{before}Habit holds. {}", after.repeat(200));
    let start = u32::try_from(before.chars().count()).expect("short");
    let mark = CharRange::new(start, start + 5).expect("a range");
    let found = surroundings(&page, mark).expect("a sentence");
    (found.before.chars().count(), found.after.chars().count())
}

#[test]
fn only_what_is_near_the_mark_surrounds_it() {
    let (before, after) = lengths_around("Men walk. ", "Men sit. ");
    assert!((600..=700).contains(&before), "{before}");
    assert!((400..=500).contains(&after), "{after}");
}

#[test]
fn as_much_surrounds_a_mark_in_any_alphabet() {
    let cyrillic = "\u{41b}\u{44e}\u{434}\u{438} \u{438}\u{434}\u{443}\u{442}. ";
    let latin = "Ludi idut. ";
    assert_eq!(cyrillic.chars().count(), latin.chars().count());
    let found = lengths_around(cyrillic, cyrillic);
    assert_eq!(found, lengths_around(latin, latin));
}
