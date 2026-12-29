use crate::page_size::page_number;

/// What a typed page number leads to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    Page(u32),
    /// No page carries the number, but the PDF has a sheet of it.
    Sheet(u32),
    Nothing,
}

/// What a page is called: the number printed on it, and where the file gives
/// none its sheet of the PDF. `labels` has one entry for each sheet.
pub fn page_name(page: u32, labels: &[Option<String>]) -> String {
    let label = usize::try_from(page).ok().and_then(|at| labels.get(at));
    match label.and_then(Option::as_deref) {
        Some(label) if is_number(label) => format!("Page {label}"),
        Some(name) => name.to_owned(),
        None => sheet_name(page),
    }
}

/// Whether a label counts pages, as "12", "iv", "A-3" and "D" do. Others, such
/// as "Cover", are names.
fn is_number(label: &str) -> bool {
    let roman = |letter: char| "ivxlcdm".contains(letter.to_ascii_lowercase());
    label.contains(|letter: char| letter.is_ascii_digit())
        || label.chars().all(roman)
        || label.chars().count() == 1
}

/// What a page is called by its place in the file alone.
pub(crate) fn sheet_name(page: u32) -> String {
    format!("Sheet {} of the PDF", u64::from(page) + 1)
}

/// The page in view among the sheets of the book.
pub fn place_name(page: u32, labels: &[Option<String>]) -> String {
    let count = labels.len();
    let label = usize::try_from(page).ok().and_then(|at| labels.get(at));
    match label.and_then(Option::as_deref) {
        Some(label) if is_number(label) => format!("Page {label} of {count}"),
        Some(name) => format!("{name}, {} of {count}", u64::from(page) + 1),
        None => format!("Sheet {} of {count}", u64::from(page) + 1),
    }
}

/// The sheet of the page a learner typed. A printed number that repeats gives
/// its first page. `labels` has one entry for each sheet.
pub fn find_page(typed: &str, labels: &[Option<String>]) -> Found {
    let typed = typed.trim();
    let sheet = || page_number(typed, u32::try_from(labels.len()).unwrap_or(u32::MAX));
    if labels.iter().all(Option::is_none) {
        return sheet().map_or(Found::Nothing, Found::Page);
    }
    let first = |same: fn(&str, &str) -> bool| {
        let carries = |label: &Option<String>| label.as_deref().is_some_and(|it| same(it, typed));
        labels.iter().position(carries)
    };
    let found = first(|label, typed| label == typed).or_else(|| first(str::eq_ignore_ascii_case));
    match found.and_then(|at| u32::try_from(at).ok()) {
        Some(page) => Found::Page(page),
        None => sheet().map_or(Found::Nothing, Found::Sheet),
    }
}
