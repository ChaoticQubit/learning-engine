use std::env;
use std::fs;
use std::process::Command as Process;

use crate::repository;

const INNER: &str = "own_repository::makes_one_repository";

/// Runs only as a child of the test below, with the variables Git gives a hook.
#[test]
#[ignore = "started by a_hook_does_not_lead_the_tests_to_its_repository"]
fn makes_one_repository() {
    let root = repository("made-in-a-hook", &[]);
    assert!(root.join(".git/HEAD").is_file());
}

#[test]
fn a_hook_does_not_lead_the_tests_to_its_repository() {
    let hooked = repository("hooked", &[]);
    let config = hooked.join(".git/config");
    let before = fs::read(&config).expect("a new repository");
    let ran = Process::new(env::current_exe().expect("this program"))
        .args(["--ignored", "--exact", INNER])
        .env("GIT_DIR", hooked.join(".git"))
        .env("GIT_WORK_TREE", &hooked)
        .output()
        .expect("it starts");
    let said = String::from_utf8_lossy(&ran.stdout);
    assert!(ran.status.success() && said.contains("1 passed"), "{said}");
    assert_eq!(fs::read(&config).expect("still there"), before);
}
