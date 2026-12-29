use super::problem::Problem;
use super::source::SourceFile;

const SOURCE_WARNING_LINES: usize = 300;
const SOURCE_LIMIT_LINES: usize = 400;
const TEST_LIMIT_LINES: usize = 500;
const CRATE_WARNING_LINES: usize = 5_000;

/// Refuses a source file that is too long and warns about one that is getting long.
pub fn file_length(file: &SourceFile) -> Vec<Problem> {
    if file.in_tests() {
        return Vec::new();
    }
    let refused = over("file-length", file, SOURCE_LIMIT_LINES);
    let warned = over("file-length", file, SOURCE_WARNING_LINES).map(Problem::into_warning);
    refused.or(warned).into_iter().collect()
}

/// Refuses a test file that is too long.
pub fn test_length(file: &SourceFile) -> Vec<Problem> {
    let found = file
        .in_tests()
        .then(|| over("test-length", file, TEST_LIMIT_LINES));
    found.flatten().into_iter().collect()
}

/// Warns about a crate whose source files hold too many lines together.
pub fn crate_length(manifest: &str, files: &[SourceFile]) -> Vec<Problem> {
    let sources = files.iter().filter(|file| !file.in_tests());
    let lines: usize = sources.map(SourceFile::lines).sum();
    if lines <= CRATE_WARNING_LINES {
        return Vec::new();
    }
    let message = format!("{lines} source lines, over {CRATE_WARNING_LINES}");
    vec![Problem::error("crate-length", manifest, 1, message).into_warning()]
}

fn over(rule: &'static str, file: &SourceFile, limit: usize) -> Option<Problem> {
    let lines = file.lines();
    let message = format!("{lines} lines, over {limit}");
    (lines > limit).then(|| Problem::error(rule, file.path(), limit + 1, message))
}
