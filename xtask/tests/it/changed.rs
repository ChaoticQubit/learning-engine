use std::fs;
use std::path::{Path, PathBuf};

use xtask::{Workspace, affected};

use super::{git, repository, text, xtask_in};

const WORKSPACE: (&str, &[u8]) = (
    "Cargo.toml",
    b"[workspace]\nresolver = \"3\"\nmembers = [\"crates/*\", \"xtask\"]\n",
);

const EVERY: [&str; 7] = ["alone", "base", "maker", "mid", "probe", "top", "xtask"];

/// A crate folder, its package name and what follows the `[package]` table.
const CRATES: [(&str, &str, &str); 7] = [
    (
        "crates/base",
        "base",
        "[dev-dependencies]\nprobe = { path = \"../probe\" }\n",
    ),
    (
        "crates/mid",
        "mid",
        "[dependencies]\nbase = { path = \"../base\" }\n",
    ),
    (
        "crates/top",
        "top",
        "[dependencies]\nmid = { path = \"../mid\" }\n",
    ),
    (
        "crates/probe",
        "probe",
        "[dev-dependencies]\nbase = { path = \"../base\" }\n",
    ),
    ("crates/alone", "alone", ""),
    (
        "crates/maker",
        "maker",
        "[build-dependencies]\nalone = { path = \"../alone\" }\n",
    ),
    ("xtask", "xtask", ""),
];

/// A scratch repository with a virtual workspace of `CRATES`.
fn crates(name: &str) -> PathBuf {
    let mut files = vec![
        (WORKSPACE.0.to_owned(), WORKSPACE.1.to_vec()),
        ("README.md".to_owned(), b"read me\n".to_vec()),
        (".gitignore".to_owned(), b"ignored.rs\n".to_vec()),
        ("crates/top/src/extra.rs".to_owned(), Vec::new()),
    ];
    for (folder, package, rest) in CRATES {
        let manifest = format!("[package]\nname = \"{package}\"\nedition = \"2024\"\n{rest}");
        files.push((format!("{folder}/Cargo.toml"), manifest.into_bytes()));
        files.push((format!("{folder}/src/lib.rs"), b"use core as a;\n".to_vec()));
    }
    let files: Vec<_> = files
        .iter()
        .map(|(p, b)| (p.as_str(), b.as_slice()))
        .collect();
    repository(name, &files)
}

fn selected(name: &str, paths: &[&str]) -> Vec<String> {
    let workspace = Workspace::of(&crates(name)).expect("the workspace is read");
    let paths: Vec<_> = paths.iter().map(|path| (*path).to_owned()).collect();
    let found = affected(&workspace, &paths);
    found.into_iter().map(str::to_owned).collect()
}

fn commit(root: &Path) {
    git(root, &["add", "--all"]);
    let identity = [
        "-c",
        "user.name=test",
        "-c",
        "user.email=test@example.invalid",
    ];
    let quiet = [
        "-c",
        "commit.gpgsign=false",
        "-c",
        "core.hooksPath=/dev/null",
    ];
    let commit = ["commit", "--quiet", "--message", "change"];
    git(root, &[&identity[..], &quiet, &commit].concat());
}

/// A repository whose `origin/develop` is its only commit.
fn published(name: &str) -> PathBuf {
    let root = crates(name);
    commit(&root);
    git(
        &root,
        &["update-ref", "refs/remotes/origin/develop", "HEAD"],
    );
    root
}

fn write(root: &Path, path: &str, text: &str) {
    fs::write(root.join(path), text).expect("the file is written");
}

fn changed(root: &Path) -> Vec<String> {
    let workspace = Workspace::of(root).expect("the workspace is read");
    workspace.changed_files().expect("Git lists the changes")
}

#[test]
fn a_change_selects_its_crate_and_the_crates_that_use_it() {
    assert_eq!(
        selected("changed-one", &["crates/mid/src/lib.rs"]),
        ["mid", "top"]
    );
}

#[test]
fn dependents_are_followed_through_a_chain_and_a_cycle() {
    let found = selected("changed-chain", &["crates/base/src/lib.rs"]);
    assert_eq!(found, ["base", "mid", "probe", "top"]);
    let found = selected("changed-cycle", &["crates/probe/src/lib.rs"]);
    assert_eq!(found, ["base", "mid", "probe", "top"]);
}

#[test]
fn a_build_dependency_counts() {
    let found = selected("changed-build", &["crates/alone/Cargo.toml"]);
    assert_eq!(found, ["alone", "maker"]);
}

#[test]
fn a_root_file_selects_every_crate() {
    let files = [
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        "clippy.toml",
        ".cargo/config.toml",
    ];
    for (number, file) in files.iter().enumerate() {
        assert_eq!(
            selected(&format!("changed-root-{number}"), &[file]),
            EVERY,
            "{file}"
        );
    }
}

#[test]
fn the_layer_rules_select_xtask() {
    assert_eq!(selected("changed-layers", &["layers.toml"]), ["xtask"]);
}

#[test]
fn a_file_outside_every_crate_selects_none() {
    let paths = [
        "README.md",
        ".github/workflows/ci.yml",
        "crates/gone/src/lib.rs",
    ];
    assert!(selected("changed-readme", &paths).is_empty());
}

#[test]
fn a_new_file_is_listed_and_an_ignored_one_is_not() {
    let root = published("changed-new");
    write(&root, "crates/mid/src/new.rs", "");
    write(&root, "crates/mid/src/ignored.rs", "");
    assert_eq!(changed(&root), ["crates/mid/src/new.rs"]);
}

#[test]
fn a_deleted_file_is_listed() {
    let root = published("changed-deleted");
    fs::remove_file(root.join("crates/top/src/extra.rs")).expect("the file goes away");
    let paths = changed(&root);
    assert_eq!(paths, ["crates/top/src/extra.rs"]);
    let workspace = Workspace::of(&root).expect("the workspace is read");
    assert_eq!(affected(&workspace, &paths), ["top"]);
}

#[test]
fn a_committed_rename_lists_both_paths() {
    let root = published("changed-renamed");
    git(&root, &["mv", "README.md", "crates/top/README.md"]);
    commit(&root);
    assert_eq!(changed(&root), ["README.md", "crates/top/README.md"]);
}

#[test]
fn a_change_taken_back_later_is_still_listed() {
    let root = published("changed-back");
    write(&root, "crates/mid/src/lib.rs", "use core as b;\n");
    commit(&root);
    write(&root, "crates/mid/src/lib.rs", "use core as a;\n");
    write(&root, "crates/top/src/lib.rs", "use core as b;\n");
    git(&root, &["add", "crates/top/src/lib.rs"]);
    write(&root, "crates/top/src/lib.rs", "use core as a;\n");
    let expected = ["crates/mid/src/lib.rs", "crates/top/src/lib.rs"];
    assert_eq!(changed(&root), expected);
}

#[test]
fn commits_that_only_origin_develop_has_are_not_listed() {
    let root = published("changed-behind");
    git(&root, &["checkout", "--quiet", "-b", "topic"]);
    git(&root, &["checkout", "--quiet", "-b", "ahead"]);
    write(&root, "README.md", "more\n");
    commit(&root);
    git(
        &root,
        &["update-ref", "refs/remotes/origin/develop", "HEAD"],
    );
    git(&root, &["checkout", "--quiet", "topic"]);
    assert!(changed(&root).is_empty());
}

/// What `check` prints about its own steps, after it refused the code.
fn refused_steps(root: &Path) -> Vec<String> {
    let output = xtask_in(root, &["check"]);
    let (out, error) = (text(&output.stdout), text(&output.stderr));
    assert_eq!(output.status.code(), Some(1), "{out}{error}");
    let steps = out.lines().filter(|line| line.starts_with("check: "));
    steps.map(str::to_owned).collect()
}

#[test]
fn check_runs_every_step_after_one_failed() {
    let root = published("changed-failing");
    write(&root, "crates/mid/src/lib.rs", "use  core as b;\n");
    let expected = [
        "check: affected crates: mid, top",
        "check: fmt: failed",
        "check: shape: ok",
        "check: layers: failed",
        "check: clippy: failed",
        "check: test: failed",
    ];
    assert_eq!(refused_steps(&root), expected);
}

#[test]
fn check_skips_the_crate_steps_when_no_crate_is_affected() {
    let root = published("changed-skipped");
    write(&root, "README.md", "more\n");
    let expected = [
        "check: affected crates: none",
        "check: fmt: ok",
        "check: shape: ok",
        "check: layers: failed",
        "check: clippy: skipped, no crate is affected",
        "check: test: skipped, no crate is affected",
    ];
    assert_eq!(refused_steps(&root), expected);
}

#[test]
fn check_without_origin_develop_exits_2_and_says_to_fetch() {
    let root = crates("changed-no-origin");
    commit(&root);
    let output = xtask_in(&root, &["check"]);
    let error = text(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "{error}");
    assert!(error.contains("origin/develop does not exist"), "{error}");
    assert!(error.contains("git fetch origin"), "{error}");
    assert!(output.stdout.is_empty(), "{}", text(&output.stdout));
}
