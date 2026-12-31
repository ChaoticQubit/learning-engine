use contract::{Place, Section, SectionRole};

/// The chapter and the section a place stands in, by their titles.
pub(crate) fn section_name(sections: &[Section], place: Place) -> Option<String> {
    let way = way_to(sections, place);
    let chapter = way.iter().find(|one| one.role == SectionRole::Chapter);
    let chapter = chapter.or(way.first())?;
    let inner = way.last()?;
    Some(match inner.level > chapter.level {
        true => format!("{}: {}", chapter.title, inner.title),
        false => chapter.title.clone(),
    })
}

/// The sections that hold `place`, each inside the one before. Of two that
/// start together the later one holds it, as in the list of the book, and one
/// that starts before the section above it holds nothing.
fn way_to(sections: &[Section], place: Place) -> Vec<&Section> {
    let holds = |one: &&Section| one.start <= place && one.end.is_none_or(|end| place < end);
    let mut way: Vec<&Section> = Vec::new();
    for section in sections.iter().filter(holds) {
        let above = way.partition_point(|one| one.level < section.level);
        let stray = above > 0 && section.start < way[above - 1].start;
        if !stray {
            way.truncate(above);
            way.push(section);
        }
    }
    way
}
