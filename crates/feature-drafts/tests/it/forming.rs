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

#[test]
fn only_what_is_near_the_mark_surrounds_it() {
    let page = format!(
        "{}Habit holds. {}",
        "Men walk. ".repeat(200),
        "Men sit. ".repeat(200)
    );
    let start = u32::try_from(page.find("Habit").expect("there")).expect("short");
    let mark = CharRange::new(start, start + 5).expect("a range");
    let found = surroundings(&page, mark).expect("a sentence");
    assert!(
        (600..=700).contains(&found.before.len()),
        "{}",
        found.before.len()
    );
    assert!(
        (400..=500).contains(&found.after.len()),
        "{}",
        found.after.len()
    );
}
