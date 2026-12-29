use contract::{PageIndex, Place, Section, SectionRole};

pub(crate) fn section(number: u32, level: u8, questions: u32) -> Section {
    Section {
        number,
        title: format!("S{number}"),
        level,
        role: SectionRole::Chapter,
        start: at(number * 10),
        end: None,
        questions,
        due: 0,
    }
}

pub(crate) fn at(page: u32) -> Place {
    Place {
        page: PageIndex::new(page),
        character: 0,
    }
}
