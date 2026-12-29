use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

use tempfile::TempDir;

use crate::{Server, program};

/// Writes down what it was started with.
const WORKS: &str =
    "#!/bin/sh\nprintf '%s\\n' \"$@\" >\"$0.new\" && /bin/mv \"$0.new\" \"$0.said\"\n";

/// Puts `script` where the system's own opener is looked for.
fn opener_in(folder: &Path, script: &str) {
    let name = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let path = folder.join(name);
    fs::write(&path, script).expect("a script");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("rights");
}

/// A folder with the stand-in, and a data folder.
fn folders(script: &str) -> (TempDir, TempDir) {
    let folder = TempDir::new().expect("a folder");
    opener_in(folder.path(), script);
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

fn in_time(mut look: impl FnMut() -> Option<String>) -> String {
    let started = Instant::now();
    loop {
        if let Some(found) = look() {
            break found;
        }
        assert!(started.elapsed() < Duration::from_secs(30), "not in time");
        sleep(Duration::from_millis(20));
    }
}

#[test]
fn the_browser_is_opened_on_the_page_and_never_told_the_key() {
    let (folder, data) = folders(WORKS);
    let server = started(folder.path(), data.path(), &["--open"]);
    let arguments = in_time(|| said(folder.path()));
    let page = data.path().join("open.html");
    assert_eq!(arguments, format!("{}\n", page.display()));
    assert!(!arguments.contains(&server.key));
}

#[test]
fn nothing_is_opened_unless_asked() {
    let (folder, data) = folders(WORKS);
    let server = started(folder.path(), data.path(), &[]);
    assert_eq!(server.get("/v1/books").status, 200);
    sleep(Duration::from_millis(500));
    assert_eq!(said(folder.path()), None);
}

#[test]
fn an_opener_that_fails_is_told_and_the_program_goes_on() {
    let (folder, data) = folders("#!/bin/sh\nexit 3\n");
    let path = folder.path().join("told");
    let mut command = program();
    command.env("PATH", folder.path()).arg("--data");
    command.arg(data.path()).arg("--open");
    command.stderr(fs::File::create(&path).expect("a file"));
    let server = Server::of(command, data.path());
    in_time(|| {
        let told = fs::read_to_string(&path).expect("the file");
        told.contains("cannot open the browser").then_some(told)
    });
    assert_eq!(server.get("/v1/books").status, 200);
}
