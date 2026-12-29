use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use crate::bench::{APP, Bench, DEAF, FAULTY, READER};

fn alive(lock: &Path) -> bool {
    File::options()
        .write(true)
        .open(lock)
        .is_ok_and(|file| file.try_lock().is_err())
}

fn wait_until(mut done: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(10);
    loop {
        if done() {
            return true;
        }
        if Instant::now() >= end {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn start_app(bench: &Bench, command: &str, page: &str) -> Child {
    Command::new(APP)
        .arg(command)
        .arg(bench.folder().root())
        .arg(bench.key_hex())
        .arg(bench.page(page))
        .env(trial::LIFE_LOCK, bench.path("alive"))
        .stdout(Stdio::piped())
        .spawn()
        .expect("app")
}

/// Waits for the app to say that its program runs, and returns the program id.
fn ready(app: &mut Child) -> u32 {
    let mut line = String::new();
    BufReader::new(app.stdout.take().expect("pipe"))
        .read_line(&mut line)
        .expect("line");
    line.trim()
        .strip_prefix("ready ")
        .expect("ready")
        .parse()
        .expect("id")
}

fn kill_by_id(id: u32) {
    let id = id.to_string();
    let mut command = if cfg!(windows) {
        Command::new("taskkill")
    } else {
        Command::new("kill")
    };
    let args: &[&str] = if cfg!(windows) {
        &["/F", "/PID", &id]
    } else {
        &["-9", &id]
    };
    assert!(command.args(args).status().expect("kill").success());
}

#[test]
fn a_killed_app_takes_its_idle_program_with_it() {
    let bench = Bench::new();
    bench.installed_program(READER);
    let mut app = start_app(&bench, "hold", "p.txt");
    ready(&mut app);
    assert!(alive(&bench.path("alive")));

    app.kill().expect("kill");
    app.wait().expect("wait");

    assert!(wait_until(|| !alive(&bench.path("alive"))));
}

#[test]
fn a_killed_app_takes_a_program_that_hangs_in_a_call_with_it() {
    let bench = Bench::new();
    bench.installed_program(FAULTY);
    let mut app = start_app(&bench, "remote", "hang.txt");
    assert!(wait_until(|| alive(&bench.path("alive"))));

    app.kill().expect("kill");
    app.wait().expect("wait");

    assert!(wait_until(|| !alive(&bench.path("alive"))));
}

#[test]
fn an_app_that_ends_takes_its_program_with_it() {
    let bench = Bench::new();
    bench.installed_program(READER);

    let status = start_app(&bench, "remote", "p.txt").wait().expect("wait");

    assert!(status.success());
    assert!(wait_until(|| !alive(&bench.path("alive"))));
}

#[test]
fn a_program_that_ignores_its_input_stays_behind_a_killed_app() {
    let bench = Bench::new();
    bench.installed_program(DEAF);
    let mut app = start_app(&bench, "hold", "p.txt");
    let program = ready(&mut app);

    app.kill().expect("kill");
    app.wait().expect("wait");
    std::thread::sleep(Duration::from_secs(2));

    assert!(
        alive(&bench.path("alive")),
        "the limit of this design no longer holds"
    );
    kill_by_id(program);
    assert!(wait_until(|| !alive(&bench.path("alive"))));
}
