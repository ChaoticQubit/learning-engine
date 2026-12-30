use contract::{Place, Section, SectionRole};

/// The chapter and the section a place stands in, by their titles.
pub(crate) fn section_name(sections: &[Section], place: Place) -> Option<String> {
    let holds = |one: &&Section| one.start <= place && one.end.is_none_or(|end| place < end);
    let holding: Vec<&Section> = sections.iter().filter(holds).collect();
    let chapter = holding.iter().find(|one| one.role == SectionRole::Chapter);
    let chapter = chapter.or(holding.iter().min_by_key(|one| one.level))?;
    let inner = holding.iter().max_by_key(|one| one.level)?;
    Some(match inner.level > chapter.level {
        true => format!("{}: {}", chapter.title, inner.title),
        false => chapter.title.clone(),
    })
}
