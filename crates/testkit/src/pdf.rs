/// A PDF written by hand, with one line of Helvetica on each page. The lines
/// are plain ASCII without brackets or backslashes.
pub fn of_pages(lines: &[&str]) -> Vec<u8> {
    with_catalog(lines, "")
}

/// [`of_pages`] with page labels, given as the pairs of a number tree such as
/// `0 << /S /r >> 3 << /S /D >>`.
pub fn numbered(lines: &[&str], nums: &str) -> Vec<u8> {
    with_catalog(lines, &format!("/PageLabels << /Nums [{nums}] >>"))
}

/// [`of_pages`] with a table of contents of one level: each title and the
/// page it starts on, counted from 0.
pub fn outlined(lines: &[&str], titles: &[(&str, usize)]) -> Vec<u8> {
    let root = 4 + lines.len() * 2;
    let entry = |at: usize| format!("{} 0 R", root + 1 + at);
    let last = titles.len().saturating_sub(1);
    let ends = format!("/First {} /Last {}", entry(0), entry(last));
    let mut table = vec![format!("<< /Type /Outlines {ends} >>")];
    for (at, (title, page)) in titles.iter().enumerate() {
        let next = (at < last).then(|| format!("/Next {}", entry(at + 1)));
        table.push(format!(
            "<< /Title ({title}) /Parent {root} 0 R /Dest [{} 0 R /Fit] {} >>",
            4 + page * 2,
            next.unwrap_or_default()
        ));
    }
    with_objects(lines, &format!("/Outlines {root} 0 R"), table)
}

fn with_catalog(lines: &[&str], catalog: &str) -> Vec<u8> {
    with_objects(lines, catalog, Vec::new())
}

fn with_objects(lines: &[&str], catalog: &str, after: Vec<String>) -> Vec<u8> {
    let kids: Vec<String> = (0..lines.len())
        .map(|at| format!("{} 0 R", 4 + at * 2))
        .collect();
    let mut objects = vec![
        format!("<< /Type /Catalog /Pages 2 0 R {catalog} >>"),
        format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            kids.join(" "),
            lines.len()
        ),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_owned(),
    ];
    for (at, line) in lines.iter().enumerate() {
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] /Contents {} 0 R \
             /Resources << /Font << /F1 3 0 R >> >> >>",
            5 + at * 2
        ));
        let content = format!("BT /F1 12 Tf 10 50 Td ({line}) Tj ET");
        objects.push(format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len()
        ));
    }
    objects.extend(after);
    file(&objects, "")
}

/// The header, the objects numbered from 1, the table of their places and the
/// trailer with `trailer` added. Object 1 is the catalog.
pub fn file(objects: &[String], trailer: &str) -> Vec<u8> {
    let mut out = String::from("%PDF-1.7\n");
    let mut places = String::new();
    for (index, body) in objects.iter().enumerate() {
        places.push_str(&format!("{:010} 00000 n \n", out.len()));
        out.push_str(&format!("{} 0 obj\n{body}\nendobj\n", index + 1));
    }
    let table = out.len();
    let count = objects.len() + 1;
    out.push_str(&format!("xref\n0 {count}\n0000000000 65535 f \n{places}"));
    out.push_str(&format!(
        "trailer\n<< /Size {count} /Root 1 0 R {trailer} >>\nstartxref\n{table}\n%%EOF\n"
    ));
    out.into_bytes()
}
