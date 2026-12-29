use contract::SectionRole::{self, BackMatter, Chapter, FrontMatter, Other, Part};
use feature_library::{Heading, roles};

/// Each line is a level, the role it should get and its title.
fn check(lines: &[(u8, SectionRole, &str)]) {
    let headings: Vec<Heading<'_>> = lines
        .iter()
        .map(|&(level, _, title)| Heading { title, level })
        .collect();
    let got = roles(&headings);
    let want: Vec<SectionRole> = lines.iter().map(|line| line.1).collect();
    assert_eq!(got, want);
}

#[test]
fn chapters_by_name_stand_between_front_and_back_matter() {
    check(&[
        (0, FrontMatter, "Cover"),
        (0, FrontMatter, "Copyright"),
        (0, FrontMatter, "Table of Contents"),
        (0, FrontMatter, "Preface"),
        (1, FrontMatter, "Who is this for?"),
        (1, FrontMatter, "References and Further Reading"),
        (0, Chapter, "Chapter 1. Tides"),
        (1, Other, "Summary"),
        (1, Other, "References"),
        (0, Chapter, "CHAPTER TWO: Winds"),
        (1, Other, "Index"),
        (0, BackMatter, "Glossary"),
        (0, BackMatter, "Index"),
        (0, BackMatter, "About the Authors"),
        (0, BackMatter, "Colophon"),
    ]);
}

#[test]
fn parts_hold_chapters() {
    check(&[
        (0, FrontMatter, "Contents"),
        (0, Other, "Introduction"),
        (0, Part, "Part One. The Coast"),
        (1, Chapter, "Chapter 1 Sand"),
        (1, Chapter, "Chapter 2 Rock"),
        (0, Part, "Part II: The Sea"),
        (1, Chapter, "Chapter 3 Salt"),
        (0, Other, "2025 Tide Table"),
        (0, Other, "Part of the Answer"),
        (0, BackMatter, "Index"),
    ]);
}

#[test]
fn numbered_titles_in_a_row_are_chapters() {
    check(&[
        (0, Chapter, "1. Overview"),
        (0, Chapter, "2. The Core"),
        (1, Other, "2.1. Profiles"),
        (1, Other, "1. First step"),
        (1, Other, "2. Second step"),
        (0, BackMatter, "Appendix A. Words"),
        (1, BackMatter, "1. Old words"),
    ]);
}

#[test]
fn a_number_with_no_neighbour_is_not_a_chapter() {
    check(&[
        (0, Other, "12 Angry Jurors"),
        (0, Other, "7. Heaven"),
        (0, Other, "1984. A Year"),
        (0, Other, "1985. Another"),
    ]);
}

#[test]
fn file_names_on_top_leave_the_level_below_to_be_judged() {
    check(&[
        (0, Other, "Cover_REV_B"),
        (0, Other, "2019-inside-cover-blank"),
        (0, Other, "final-text"),
        (1, FrontMatter, "Preface to the 9th edition"),
        (1, Chapter, "1. Introduction"),
        (1, Chapter, "2. The system"),
        (2, Other, "1. A list"),
        (2, Other, "2. A list"),
        (1, BackMatter, "Appendix 1. Decisions"),
        (1, Other, "List of acronyms used"),
        (1, BackMatter, "Index"),
    ]);
}

#[test]
fn a_title_whose_sections_carry_its_number_is_a_chapter() {
    check(&[
        (0, FrontMatter, "Abstract"),
        (0, Chapter, "THE FUNDAMENTALS"),
        (1, Other, "2.1   RULES"),
        (1, Other, "2.2   SHAPES"),
        (0, Chapter, "THE CONTROLS"),
        (1, Other, "3.1   ACCESS"),
        (1, Other, "A WRAPPED FAMILY"),
        (1, Other, "3.2   AUDIT"),
        (0, Other, "Mixed"),
        (1, Other, "4.1 One"),
        (1, Other, "5.1 Two"),
        (0, BackMatter, "REFERENCES"),
        (0, BackMatter, "ACRONYMS"),
    ]);
}

#[test]
fn an_introduction_and_unnumbered_titles_stay_unsure() {
    check(&[
        (0, Other, "Introduction"),
        (0, Other, "State Space Models"),
        (1, Other, "Motivation"),
        (0, Other, "Conclusion"),
        (0, Other, "Acknowledgments"),
        (0, BackMatter, "References"),
    ]);
}

#[test]
fn a_word_for_either_end_is_judged_by_its_place() {
    check(&[
        (0, FrontMatter, "About the Author"),
        (0, Chapter, "Chapter 1"),
        (0, Other, "Acknowledgements"),
        (0, Chapter, "Chapter 2"),
        (0, BackMatter, "Acknowledgments"),
    ]);
}
