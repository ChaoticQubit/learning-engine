use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

use tempfile::TempDir;

use crate::{Server, program};

/// Stands where the system's own opener is looked for, and writes down what it
/// was started with.
fn opener_in(folder: &Path) {
    let name = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let script = "#!/bin/sh\nprintf '%s\\n' \"$@\" >\"$0.new\" && /bin/mv \"$0.new\" \"$0.said\"\n";
    let path = folder.join(name);
    fs::write(&path, script).expect("a script");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("rights");
}

/// A folder with the stand-in, and a data folder.
fn folders() -> (TempDir, TempDir) {
    let folder = TempDir::new().expect("a folder");
    opener_in(folder.path());
    (folder, TempDir::new().expect("a folder"))
}

fn started(folder: &Path, data: &Path, words: &[&str]) -> Server {
    let mut command = program();
    command.env("PATH", folder).arg("--data").arg(data);
    command.args(words);
    Server::of(command, data)
}

fn said(folder: &Path) -> Option<String> {
    let name = if cfg!(target_os = "macos") {
        "open.said"
    } else {
        "xdg-open.said"
    };
    fs::read_to_string(folder.join(name)).ok()
}

#[test]
fn the_browser_is_opened_on_the_page_and_never_told_the_key() {
    let (folder, data) = folders();
    let server = started(folder.path(), data.path(), &["--open"]);
    let started = Instant::now();
    let arguments = loop {
        if let Some(arguments) = said(folder.path()) {
            break arguments;
        }
        assert!(started.elapsed() < Duration::from_secs(30), "not opened");
        sleep(Duration::from_millis(20));
    };
    let page = data.path().join("open.html");
    assert_eq!(arguments, format!("{}\n", page.display()));
    assert!(!arguments.contains(&server.key));
}

#[test]
fn nothing_is_opened_unless_asked() {
    let (folder, data) = folders();
    let server = started(folder.path(), data.path(), &[]);
    assert_eq!(server.get("/v1/books").status, 200);
    sleep(Duration::from_millis(500));
    assert_eq!(said(folder.path()), None);
}
