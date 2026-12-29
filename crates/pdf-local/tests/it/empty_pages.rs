//! Books of empty pages, for what a file says about its pages.

use testkit::pdf::file;

/// A book whose pages have these further entries, as the objects numbered from
/// 3. `catalog` is added to the catalog, and `extra` are the objects after the
/// pages.
pub(crate) fn book(pages: &[&str], catalog: &str, extra: &[String]) -> Vec<u8> {
    let kids: Vec<String> = (0..pages.len())
        .map(|at| format!("{} 0 R", 3 + at))
        .collect();
    let mut objects = vec![
        format!("<< /Type /Catalog /Pages 2 0 R {catalog} >>"),
        format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            kids.join(" "),
            pages.len()
        ),
    ];
    objects.extend(
        pages
            .iter()
            .map(|more| format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] {more} >>")),
    );
    objects.extend_from_slice(extra);
    file(&objects, "")
}
