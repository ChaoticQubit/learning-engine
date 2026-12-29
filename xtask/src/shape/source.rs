use super::problem::Problem;

/// A Rust file that was read and parsed, with its path from the workspace root.
pub struct SourceFile {
    path: String,
    lines: usize,
    ast: syn::File,
}

impl SourceFile {
    /// Parses `text`, or says at which line it is not Rust.
    pub fn parse(path: &str, text: &str) -> Result<Self, Problem> {
        let ast = syn::parse_file(text).map_err(|error| {
            let line = error.span().start().line;
            Problem::error("parse", path, line, format!("does not parse: {error}"))
        })?;
        Ok(Self {
            path: path.to_owned(),
            lines: text.lines().count(),
            ast,
        })
    }

    pub(super) fn path(&self) -> &str {
        &self.path
    }

    pub(super) const fn lines(&self) -> usize {
        self.lines
    }

    pub(super) const fn ast(&self) -> &syn::File {
        &self.ast
    }

    pub(super) fn file_name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or_default()
    }

    /// True for a file under a `tests` folder.
    pub(super) fn in_tests(&self) -> bool {
        self.path
            .split('/')
            .rev()
            .skip(1)
            .any(|part| part == "tests")
    }
}
