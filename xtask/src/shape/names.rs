use super::problem::Problem;

const REFUSED_NAMES: [&str; 6] = [
    "utils",
    "util",
    "common",
    "helpers",
    "helper_functions",
    "misc",
];

/// Refuses a file or folder on `path` that is named for no purpose.
pub fn refused_names(path: &str) -> Vec<Problem> {
    let parts: Vec<_> = path.split('/').collect();
    let named = parts.iter().enumerate().filter_map(|(index, part)| {
        let name = part.strip_suffix(".rs").unwrap_or(part);
        refused(name).then(|| problem(&parts[..=index].join("/"), name))
    });
    named.collect()
}

/// Refuses a crate that is named for no purpose.
pub fn refused_crate_name(name: &str, manifest: &str) -> Vec<Problem> {
    let found = refused(name).then(|| problem(manifest, name));
    found.into_iter().collect()
}

fn refused(name: &str) -> bool {
    let name = name.to_lowercase().replace('-', "_");
    REFUSED_NAMES.contains(&name.as_str())
}

fn problem(path: &str, name: &str) -> Problem {
    let message = format!("`{name}` is a refused name, say what it holds");
    Problem::error("name", path, 1, message)
}
