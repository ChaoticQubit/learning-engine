use std::collections::BTreeSet;

use contract::SectionRole;

use crate::title_words::{Named, major, named};

/// What the role of an entry of a table of contents is worked out from.
#[derive(Clone, Copy, Debug)]
pub struct Heading<'a> {
    pub title: &'a str,
    pub level: u8,
}

/// The role of each entry of a table of contents, given in reading order.
/// Where the titles and the places do not make it sure, it is `Other`.
pub fn roles(headings: &[Heading<'_>]) -> Vec<SectionRole> {
    let names: Vec<Named> = headings.iter().map(|entry| named(entry.title)).collect();
    let numbering = Numbering::of(headings, &names);
    let own: Vec<SectionRole> = (0..headings.len())
        .map(|at| own_role(headings, names[at], at, &numbering))
        .collect();
    in_their_places(headings, &names, &own)
}

/// How a book that does not write `Chapter` numbers its chapters.
struct Numbering {
    /// The book writes `Chapter`, so a number alone means something else.
    named: bool,
    /// The highest level with two numbers in a row, and the numbers there.
    row: Option<(u8, BTreeSet<u32>)>,
}

impl Numbering {
    fn of(headings: &[Heading<'_>], names: &[Named]) -> Self {
        let mut levels: Vec<u8> = headings.iter().map(|entry| entry.level).collect();
        levels.sort_unstable();
        levels.dedup();
        let row = levels.into_iter().find_map(|level| {
            let on_level = headings.iter().zip(names);
            let numbers: BTreeSet<u32> = on_level
                .filter_map(|(entry, name)| match name {
                    Named::Numbered(number) if entry.level == level => Some(*number),
                    _ => None,
                })
                .collect();
            let in_a_row = numbers.iter().any(|n| numbers.contains(&(n + 1)));
            in_a_row.then_some((level, numbers))
        });
        Self {
            named: names.contains(&Named::Chapter),
            row,
        }
    }

    fn holds(&self, level: u8, number: u32) -> bool {
        let next_to = |numbers: &BTreeSet<u32>| {
            numbers.contains(&(number + 1)) || numbers.contains(&(number - 1))
        };
        let row = self.row.as_ref();
        !self.named && row.is_some_and(|(of, numbers)| *of == level && next_to(numbers))
    }
}

/// The role by the entry itself and what stands below it.
fn own_role(
    headings: &[Heading<'_>],
    name: Named,
    at: usize,
    numbering: &Numbering,
) -> SectionRole {
    match name {
        Named::Front => SectionRole::FrontMatter,
        Named::Back => SectionRole::BackMatter,
        Named::Part => SectionRole::Part,
        Named::Chapter => SectionRole::Chapter,
        Named::Numbered(number) if numbering.holds(headings[at].level, number) => {
            SectionRole::Chapter
        }
        Named::Plain if !numbering.named && sections_share_a_number(&headings[at..]) => {
            SectionRole::Chapter
        }
        _ => SectionRole::Other,
    }
}

/// Whether two or more entries right below the first one are numbered `N.1`,
/// `N.2` with one `N`.
fn sections_share_a_number(from: &[Heading<'_>]) -> bool {
    let Some((top, rest)) = from.split_first() else {
        return false;
    };
    let below = rest.iter().take_while(|entry| entry.level > top.level);
    let right_below = below.filter(|entry| entry.level == top.level + 1);
    let majors: Vec<u32> = right_below.filter_map(|entry| major(entry.title)).collect();
    majors.len() > 1 && majors.iter().all(|number| *number == majors[0])
}

/// Nothing inside a chapter is one of the book's large pieces, what is inside
/// front or back matter belongs to it, and a word for either end is read by
/// where it stands.
fn in_their_places(
    headings: &[Heading<'_>],
    names: &[Named],
    own: &[SectionRole],
) -> Vec<SectionRole> {
    let body = |role: &SectionRole| matches!(role, SectionRole::Chapter | SectionRole::Part);
    let first = own.iter().position(body);
    let last = own.iter().rposition(body);
    let mut above: Vec<(u8, SectionRole)> = Vec::new();
    let mut made = Vec::new();
    for (at, entry) in headings.iter().enumerate() {
        above.retain(|(level, _)| *level < entry.level);
        let either = names[at] == Named::Either;
        let by_place = match (first, last) {
            (Some(first), _) if either && at < first => SectionRole::FrontMatter,
            (_, Some(last)) if either && at > last => SectionRole::BackMatter,
            _ => own[at],
        };
        let role = within(&above).unwrap_or(by_place);
        above.push((entry.level, role));
        made.push(role);
    }
    made
}

/// The role that the entries above give, if they give one.
fn within(above: &[(u8, SectionRole)]) -> Option<SectionRole> {
    above.iter().find_map(|(_, role)| match role {
        SectionRole::Chapter => Some(SectionRole::Other),
        SectionRole::FrontMatter | SectionRole::BackMatter => Some(*role),
        SectionRole::Part | SectionRole::Other => None,
    })
}
