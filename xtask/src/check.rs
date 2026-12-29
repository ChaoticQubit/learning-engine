use std::path::Path;

use crate::changed::affected;
use crate::layers::check as check_layers;
use crate::problem::Problem;
use crate::program::{cargo, passes};
use crate::shape::check as check_shape;
use crate::workspace::{Unable, Workspace};

const FMT: [&str; 5] = ["fmt", "--all", "--check", "--", "-l"];
const CLIPPY: [&str; 3] = ["clippy", "--all-targets", "--locked"];
const DENY_WARNINGS: [&str; 3] = ["--", "-D", "warnings"];
const TEST: [&str; 2] = ["test", "--locked"];

/// Runs every step on what the changes can break, and says whether all passed.
pub(crate) fn check(dir: &Path) -> Result<bool, Unable> {
    let workspace = Workspace::of(dir)?;
    let changed = workspace.changed_files()?;
    let crates = affected(&workspace, &changed);
    println!("check: affected crates: {}", named(&crates));
    let root = workspace.root();
    let results = [
        report("fmt", run_cargo(root, &FMT)),
        report("shape", shape(root)),
        report("layers", layers(root)),
        on_crates("clippy", root, &crates, (&CLIPPY, &DENY_WARNINGS)),
        on_crates("test", root, &crates, (&TEST, &[])),
    ];
    Ok(!results.contains(&false))
}

pub(crate) fn shape(dir: &Path) -> Result<bool, Unable> {
    let report = check_shape(dir)?;
    let (problems, refused) = (report.problems(), report.refused());
    Ok(print(problems, refused, &report.summary()))
}

pub(crate) fn layers(dir: &Path) -> Result<bool, Unable> {
    let layers = check_layers(dir)?;
    let summary = format!("layers: ok, crates: {}", layers.crates);
    let refused = !layers.problems.is_empty();
    Ok(print(&layers.problems, refused, &summary))
}

/// Prints what a check found, and the summary only when the check passes.
fn print(problems: &[Problem], refused: bool, summary: &str) -> bool {
    for problem in problems {
        println!("{problem}");
    }
    if !refused {
        println!("{summary}");
    }
    !refused
}

fn named(crates: &[&str]) -> String {
    if crates.is_empty() {
        return "none".to_owned();
    }
    crates.join(", ")
}

fn run_cargo(root: &Path, args: &[&str]) -> Result<bool, Unable> {
    passes(cargo(root).args(args), &format!("cargo {}", args[0]))
}

/// Runs a cargo step for `crates`, with the arguments before and after them.
fn on_crates(step: &str, root: &Path, crates: &[&str], around: (&[&str], &[&str])) -> bool {
    if crates.is_empty() {
        println!("check: {step}: skipped, no crate is affected");
        return true;
    }
    let (before, after) = around;
    let selected = crates.iter().flat_map(|name| ["-p", name]);
    let args: Vec<_> = before.iter().copied().chain(selected).collect();
    report(step, run_cargo(root, &[&args[..], after].concat()))
}

fn report(step: &str, result: Result<bool, Unable>) -> bool {
    let passed = result.unwrap_or_else(|error| {
        println!("{error}");
        false
    });
    let word = if passed { "ok" } else { "failed" };
    println!("check: {step}: {word}");
    passed
}
