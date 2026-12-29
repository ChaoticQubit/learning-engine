mod changed;
mod layers;
mod own_repository;
mod shape;
mod workspace;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command as Process, Output};

use xtask::{Command, CommandError};

/// `program` in `dir`, without what Git tells a hook about its own repository.
fn process(program: &str, dir: &Path) -> Process {
    let mut process = Process::new(program);
    process.current_dir(dir);
    for name in [
        "GIT_COMMON_DIR",
        "GIT_DIR",
        "GIT_INDEX_FILE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_WORK_TREE",
    ] {
        process.env_remove(name);
    }
    process
}

fn xtask(args: &[&str]) -> Output {
    xtask_in(Path::new("."), args)
}

fn xtask_in(dir: &Path, args: &[&str]) -> Output {
    process(env!("CARGO_BIN_EXE_xtask"), dir)
        .args(args)
        .output()
        .expect("the xtask binary starts")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// A new Git repository that holds a root package and `files`, which may replace its own.
fn repository(name: &str, files: &[(&str, &[u8])]) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if root.exists() {
        fs::remove_dir_all(&root).expect("the old repository goes away");
    }
    let manifest = "[package]\nname = \"scratch\"\nedition = \"2024\"\n\n[workspace]\n";
    let base = [("Cargo.toml", manifest.as_bytes()), ("src/lib.rs", b"")];
    for (path, bytes) in base.iter().chain(files) {
        let path = root.join(path);
        let folder = path.parent().expect("the file is in the repository");
        fs::create_dir_all(folder).expect("the folder is made");
        fs::write(path, bytes).expect("the file is written");
    }
    git(&root, &["init", "--quiet"]);
    root
}

fn git(root: &Path, args: &[&str]) {
    let status = process("git", root).args(args).status();
    assert!(status.expect("git starts").success());
}

#[test]
fn parses_help() {
    assert_eq!(Command::parse(Some("help")), Ok(Command::Help));
}

#[test]
fn parse_keeps_the_unknown_name() {
    let error = CommandError::Unknown("shpae".to_owned());
    assert_eq!(Command::parse(Some("shpae")), Err(error));
}

#[test]
fn parse_needs_a_command() {
    assert_eq!(Command::parse(None), Err(CommandError::Missing));
}

#[test]
fn help_lists_the_commands_and_succeeds() {
    let output = xtask(&["help"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(text(&output.stdout).contains("help"));
    assert!(output.stderr.is_empty());
}

#[test]
fn unknown_command_exits_2_and_names_it() {
    let output = xtask(&["shpae"]);
    let error = text(&output.stderr);
    assert_eq!(output.status.code(), Some(2));
    assert!(error.contains("unknown command `shpae`"), "{error}");
    assert!(error.contains("known commands: help"), "{error}");
}

#[test]
fn no_argument_exits_2_and_lists_the_commands() {
    let output = xtask(&[]);
    let error = text(&output.stderr);
    assert_eq!(output.status.code(), Some(2));
    assert!(error.contains("no command given"), "{error}");
    assert!(error.contains("known commands: help"), "{error}");
}
