use std::fs;

use xtask::{Member, Workspace};

use super::{git, repository};

const NESTED: [(&str, &[u8]); 5] = [
    (
        "Cargo.toml",
        b"[workspace]\nresolver = \"3\"\nmembers = [\"outer\", \"outer/inner\"]\n",
    ),
    (
        "outer/Cargo.toml",
        b"[package]\nname = \"outer-crate\"\nedition = \"2024\"\n",
    ),
    ("outer/src/lib.rs", b""),
    (
        "outer/inner/Cargo.toml",
        b"[package]\nname = \"inner\"\nedition = \"2024\"\n\n[lib]\nname = \"renamed\"\n",
    ),
    ("outer/inner/src/lib.rs", b""),
];

fn workspace(name: &str, files: &[(&str, &[u8])]) -> Workspace {
    Workspace::of(&repository(name, files)).expect("the workspace is read")
}

fn sorted(mut names: Vec<String>) -> Vec<String> {
    names.sort();
    names
}

#[test]
fn members_are_listed_with_their_folders() {
    let workspace = workspace("workspace-members", &NESTED);
    let members = workspace.members().iter();
    let mut found: Vec<_> = members.map(|m| (m.name(), m.dir())).collect();
    found.sort_unstable();
    assert_eq!(found, [("inner", "outer/inner"), ("outer-crate", "outer")]);
    let manifests = workspace.members().iter().map(Member::manifest).collect();
    let expected = ["outer/Cargo.toml", "outer/inner/Cargo.toml"];
    assert_eq!(sorted(manifests), expected);
}

#[test]
fn the_deepest_crate_folder_owns_a_file() {
    let workspace = workspace("workspace-owner", &NESTED);
    let owner = |path| workspace.owner(path).map(Member::name);
    assert_eq!(owner("outer/src/a.rs"), Some("outer-crate"));
    assert_eq!(owner("outer/inner/src/a.rs"), Some("inner"));
    assert_eq!(owner("outer/innermost.rs"), Some("outer-crate"));
    assert_eq!(owner("outerx/a.rs"), None);
}

#[test]
fn the_root_package_owns_what_no_other_crate_holds() {
    let workspace = workspace("workspace-root", &[]);
    let found: Vec<_> = workspace.members().iter().map(Member::dir).collect();
    assert_eq!(found, [""]);
    assert_eq!(workspace.members()[0].manifest(), "Cargo.toml");
    let owner = workspace.owner("build/a.rs").map(Member::name);
    assert_eq!(owner, Some("scratch"));
}

#[test]
fn a_crate_is_reached_by_its_library_and_package_names() {
    let workspace = workspace("workspace-libraries", &NESTED);
    let members = workspace.members().iter();
    let libraries: Vec<_> = members.flat_map(Member::library_names).cloned().collect();
    assert_eq!(sorted(libraries), ["outer_crate", "renamed"]);
    let mut names = sorted(workspace.crate_names());
    names.dedup();
    assert_eq!(names, ["inner", "outer_crate", "renamed"]);
}

#[test]
fn new_rust_files_are_listed_and_ignored_ones_are_not() {
    let files: [(&str, &[u8]); 4] = [
        (".gitignore", b"skip/\n"),
        ("skip/a.rs", b""),
        ("src/new.rs", b""),
        ("notes.txt", b""),
    ];
    let listed = workspace("workspace-listed", &files).rust_files();
    assert_eq!(listed.expect("git lists"), ["src/lib.rs", "src/new.rs"]);
}

#[test]
fn a_deleted_file_that_git_still_lists_is_skipped() {
    let root = repository("workspace-deleted", &[("src/gone.rs", b"")]);
    git(&root, &["add", "src/gone.rs"]);
    fs::remove_file(root.join("src/gone.rs")).expect("the file goes away");
    let workspace = Workspace::of(&root).expect("the workspace is read");
    let listed = workspace.rust_files().expect("git lists");
    assert_eq!(listed, ["src/gone.rs", "src/lib.rs"]);
    let text = workspace.read("src/gone.rs").expect("a deletion is fine");
    assert_eq!(text, None);
}

#[test]
fn an_unreadable_file_is_named() {
    let workspace = workspace("workspace-unreadable", &[("src/b.rs", b"\xff\xfe")]);
    let error = workspace.read("src/b.rs").expect_err("it is not text");
    let line = error.to_string();
    assert!(line.starts_with("cannot check: src/b.rs: "), "{line}");
}

#[test]
fn a_broken_manifest_says_what_failed() {
    let root = repository("workspace-broken", &[("Cargo.toml", b"[package\n")]);
    let error = Workspace::of(&root).err().expect("the manifest is broken");
    let line = error.to_string();
    assert!(line.starts_with("cannot check: cargo metadata: "), "{line}");
}
