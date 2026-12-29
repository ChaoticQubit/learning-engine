use std::collections::BTreeMap;
use std::path::Path;

use crate::workspace::{Unable, Workspace};

use super::names::{refused_crate_name, refused_names};
use super::size::{crate_length, file_length, test_length};
use super::source::SourceFile;
use super::syntax::{allow_attribute, facade, inline_tests, own_wildcard};
use crate::problem::{Problem, Severity};

type FileRule = fn(&SourceFile) -> Vec<Problem>;

const FILE_RULES: [FileRule; 5] = [
    file_length,
    test_length,
    facade,
    inline_tests,
    allow_attribute,
];

/// Everything the check found.
pub(crate) struct Report {
    problems: Vec<Problem>,
    files: usize,
}

impl Report {
    pub(crate) fn problems(&self) -> &[Problem] {
        &self.problems
    }

    pub(crate) fn refused(&self) -> bool {
        self.problems
            .iter()
            .any(|problem| problem.severity == Severity::Error)
    }

    pub(crate) fn summary(&self) -> String {
        let warnings = self.problems.len();
        format!("shape: ok, files: {}, warnings: {warnings}", self.files)
    }
}

/// Checks the workspace that holds `dir`.
pub(crate) fn check(dir: &Path) -> Result<Report, Unable> {
    let workspace = Workspace::of(dir)?;
    let crate_names = workspace.crate_names();
    let mut problems = name_problems(&workspace);
    let mut crates: BTreeMap<String, Vec<SourceFile>> = BTreeMap::new();
    let mut files = 0;
    for path in workspace.rust_files()? {
        let Some(text) = workspace.read(&path)? else {
            continue;
        };
        files += 1;
        problems.extend(refused_names(&path));
        match SourceFile::parse(&path, &text) {
            Ok(file) => {
                problems.extend(file_problems(&file, &crate_names));
                if let Some(owner) = workspace.owner(&path) {
                    crates.entry(owner.manifest()).or_default().push(file);
                }
            }
            Err(problem) => problems.push(problem),
        }
    }
    for (manifest, sources) in &crates {
        problems.extend(crate_length(manifest, sources));
    }
    problems.sort();
    problems.dedup();
    Ok(Report { problems, files })
}

fn name_problems(workspace: &Workspace) -> Vec<Problem> {
    let mut problems = Vec::new();
    for member in workspace.members() {
        problems.extend(refused_crate_name(member.name(), &member.manifest()));
        if !member.dir().is_empty() {
            problems.extend(refused_names(member.dir()));
        }
    }
    problems
}

fn file_problems(file: &SourceFile, crate_names: &[String]) -> Vec<Problem> {
    let mut problems: Vec<_> = FILE_RULES.iter().flat_map(|rule| rule(file)).collect();
    problems.extend(own_wildcard(file, crate_names));
    problems
}
