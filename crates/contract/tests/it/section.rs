use contract::{PageIndex, Place, Section, SectionRole};
use pinned::pinned;

#[test]
fn a_section_names_its_role_places_and_counts() {
    let section = Section {
        number: 4,
        title: "t".into(),
        level: 1,
        role: SectionRole::FrontMatter,
        start: Place {
            page: PageIndex::new(2),
            character: 7,
        },
        end: None,
        questions: 3,
        due: 1,
    };
    let json = concat!(
        r#"{"number":4,"title":"t","level":1,"role":"front-matter","start":{"page":2,"character":7},"#,
        r#""end":null,"questions":3,"due":1}"#
    );
    pinned(section, json);
}

#[test]
fn every_role_has_its_word() {
    for (role, word) in [
        (SectionRole::Chapter, "chapter"),
        (SectionRole::Part, "part"),
        (SectionRole::FrontMatter, "front-matter"),
        (SectionRole::BackMatter, "back-matter"),
        (SectionRole::Other, "other"),
    ] {
        pinned(role, &format!(r#""{word}""#));
    }
}

#[test]
fn a_later_page_comes_after_any_character_of_an_earlier_one() {
    let at = |page, character| Place {
        page: PageIndex::new(page),
        character,
    };

    assert!(at(1, 900) < at(2, 0));
    assert!(at(2, 0) < at(2, 1));
}
