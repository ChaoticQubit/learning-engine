use std::net::TcpListener;

use tempfile::TempDir;

use crate::{Server, program};

#[test]
fn a_second_program_on_one_folder_stops_and_says_why() {
    let data = TempDir::new().expect("a folder");
    let first = Server::start(data.path());
    let second = program()
        .args(["--port", "0", "--data"])
        .arg(data.path())
        .output()
        .expect("it runs");
    assert!(!second.status.success());
    let said = String::from_utf8_lossy(&second.stderr);
    assert!(said.contains("already"), "{said}");
    assert_eq!(first.get("/v1/books").status, 200);
    first.stop();
    Server::start(data.path()).stop();
}

#[test]
fn a_port_in_use_or_a_word_it_does_not_know_stops_it() {
    let data = TempDir::new().expect("a folder");
    let taken = TcpListener::bind(("127.0.0.1", 0)).expect("a port");
    let port = taken.local_addr().expect("an address").port().to_string();
    let cases = [
        vec!["--port", port.as_str()],
        vec!["--port", "many"],
        vec!["--port"],
        vec!["--address", "0.0.0.0"],
        vec!["--ollama"],
        vec!["--ollama", ""],
    ];
    for words in cases {
        let ran = program()
            .arg("--data")
            .arg(data.path())
            .args(&words)
            .output()
            .expect("it runs");
        assert!(!ran.status.success(), "{words:?}");
        assert!(ran.stdout.is_empty() && !ran.stderr.is_empty(), "{words:?}");
    }
}

#[test]
fn a_model_is_used_only_when_one_is_named() {
    let data = TempDir::new().expect("a folder");
    let drafts = "/v1/books/00000000-0000-0000-0000-000000000009/drafts";
    let body = br#"{"page":0,"range":{"start":0,"end":1},"wanted":{"kinds":["typed"],"count":1}}"#;
    let without = Server::start(data.path());
    let answer = without.post(drafts, "application/json", body);
    assert_eq!(answer.status, 503);
    without.stop();
    let mut command = program();
    command.arg("--data").arg(data.path());
    command.args(["--ollama", "no-such-model:0b"]);
    let named = Server::of(command);
    let answer = named.post(drafts, "application/json", body);
    assert_eq!(answer.status, 404);
    named.stop();
}

/// Ctrl+C and the rights of a folder are tried the way Unix has them.
#[cfg(unix)]
mod unix {
    use std::io::Write;
    use std::net::TcpStream;
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;
    use std::thread::sleep;
    use std::time::{Duration, Instant};

    use tempfile::TempDir;

    use crate::{Server, answer, program};

    #[test]
    fn the_usual_folder_is_made_for_its_owner_only() {
        let home = TempDir::new().expect("a folder");
        let mut command = program();
        command.env("HOME", home.path()).env_remove("XDG_DATA_HOME");
        Server::of(command).stop();
        let below = if cfg!(target_os = "macos") {
            "Library/Application Support/learning-engine"
        } else {
            ".local/share/learning-engine"
        };
        let folder = home.path().join(below);
        let rights = folder.metadata().expect("the folder").permissions();
        assert_eq!(rights.mode() & 0o777, 0o700);
        assert!(folder.join("learning.db").is_file());
    }

    fn interrupt(server: &Server) {
        let id = server.child.id().to_string();
        let sent = Command::new("kill").args(["-INT", &id]).status();
        assert!(sent.expect("kill runs").success());
    }

    /// Sends the head of a request and holds its body back.
    fn half_sent(server: &Server) -> TcpStream {
        let mut stream = server.connect();
        let head = format!(
            "POST /v1/questions HTTP/1.1\r\nhost: {}\r\nconnection: close\r\n\
             content-type: application/json\r\ncontent-length: 2\r\n\r\n",
            server.host()
        );
        stream.write_all(head.as_bytes()).expect("sent");
        sleep(Duration::from_millis(500));
        stream
    }

    #[test]
    fn ctrl_c_lets_a_running_request_end() {
        let data = TempDir::new().expect("a folder");
        let mut server = Server::start(data.path());
        let mut running = half_sent(&server);
        interrupt(&server);
        sleep(Duration::from_millis(500));
        running.write_all(b"{}").expect("sent");
        assert_eq!(answer(running).status, 400);
        assert!(server.ended().success());
    }

    #[test]
    fn ctrl_c_does_not_wait_more_than_10_seconds() {
        let data = TempDir::new().expect("a folder");
        let mut server = Server::start(data.path());
        let _running = half_sent(&server);
        let told = Instant::now();
        interrupt(&server);
        assert!(server.ended().success());
        let waited = told.elapsed();
        assert!((9..20).contains(&waited.as_secs()), "{waited:?}");
    }
}
