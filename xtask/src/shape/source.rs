/// A Rust file that was read, with its path from the workspace root.
pub struct SourceFile {
    path: String,
    lines: usize,
}

impl SourceFile {
    pub fn new(path: &str, text: &str) -> Self {
        Self {
            path: path.to_owned(),
            lines: text.lines().count(),
        }
    }

    pub(super) fn path(&self) -> &str {
        &self.path
    }

    pub(super) const fn lines(&self) -> usize {
        self.lines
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
