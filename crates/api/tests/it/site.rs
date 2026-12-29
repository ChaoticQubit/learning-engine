use std::path::PathBuf;

use api::site;
use axum::body::Body;
use axum::http::{Method, Request, header};
use tempfile::TempDir;

use crate::{Answer, App, ByHeader};

const PORT: u16 = 4710;
const OURS: &str = "127.0.0.1:4710";

fn served(screens: Option<PathBuf>) -> App {
    App::on(|engine| site(engine, ByHeader, PORT, screens))
}

async fn ask(app: &App, method: Method, path: &str, headers: &[(&str, &str)]) -> Answer {
    let mut request = Request::builder().method(method).uri(path);
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let request = request.header("x-learner", "1").body(Body::empty());
    app.send(request.expect("a request")).await
}

async fn get(app: &App, path: &str) -> Answer {
    ask(app, Method::GET, path, &[("host", OURS)]).await
}

/// A folder of screens, with a file beside it that must stay unread.
fn screens() -> (TempDir, PathBuf) {
    let dir = TempDir::new().expect("a folder");
    let root = dir.path().join("screens");
    std::fs::create_dir_all(root.join("assets")).expect("folders");
    let files = [
        ("screens/index.html", "<p>home</p>"),
        ("screens/assets/app.wasm", "wasm"),
        ("screens/.hidden", "hidden"),
        ("secret", "secret"),
    ];
    for (name, text) in files {
        std::fs::write(dir.path().join(name), text).expect("a file");
    }
    (dir, root)
}

fn assert_guarded(answer: &Answer) {
    let policy = answer.headers[header::CONTENT_SECURITY_POLICY].to_str();
    let policy = policy.expect("plain text");
    for part in [
        "default-src 'self'",
        "'wasm-unsafe-eval'",
        "img-src 'self' blob:;",
        "frame-ancestors 'none'",
    ] {
        assert!(policy.contains(part), "{policy}");
    }
    assert_eq!(answer.headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    assert_eq!(answer.headers[header::REFERRER_POLICY], "no-referrer");
    assert_eq!(
        answer.headers["cross-origin-resource-policy"],
        "same-origin"
    );
    assert!(
        !answer
            .headers
            .contains_key(header::ACCESS_CONTROL_ALLOW_ORIGIN)
    );
}

#[tokio::test]
async fn only_the_two_names_of_this_machine_are_a_host() {
    let app = served(None);
    for host in [OURS, "localhost:4710"] {
        let answer = ask(&app, Method::GET, "/v1/books", &[("host", host)]).await;
        assert_eq!(answer.status.as_u16(), 200, "{host}");
        assert_guarded(&answer);
    }
    let wrong = [
        "evil.example:4710",
        "127.0.0.1",
        "127.0.0.1:80",
        "[::1]:4710",
    ];
    for host in wrong {
        for path in ["/v1/books", "/", "/nothing"] {
            let answer = ask(&app, Method::GET, path, &[("host", host)]).await;
            assert_eq!(answer.status.as_u16(), 403, "{host} {path}");
            assert_eq!(answer.json()["code"], "not-allowed");
            assert_guarded(&answer);
        }
    }
    let none = ask(&app, Method::GET, "/v1/books", &[]).await;
    assert_eq!(none.status.as_u16(), 403);
    let two = [("host", OURS), ("host", "evil.example")];
    let two = ask(&app, Method::GET, "/v1/books", &two).await;
    assert_eq!(two.status.as_u16(), 403);
}

#[tokio::test]
async fn an_origin_is_one_of_the_two_or_the_request_is_refused() {
    let app = served(None);
    let origins = [
        ("http://127.0.0.1:4710", 200),
        ("http://localhost:4710", 200),
        ("https://localhost:4710", 403),
        ("http://localhost:3000", 403),
        ("http://evil.example", 403),
        ("null", 403),
    ];
    for (origin, status) in origins {
        let headers = [("host", OURS), ("origin", origin)];
        let answer = ask(&app, Method::GET, "/v1/books", &headers).await;
        assert_eq!(answer.status.as_u16(), status, "{origin}");
    }
    let preflight = [("host", OURS), ("origin", "http://evil.example")];
    let preflight = ask(&app, Method::OPTIONS, "/v1/books", &preflight).await;
    assert_eq!(preflight.status.as_u16(), 403);
    assert_guarded(&preflight);
}

/// A browser leaves `origin` out for a picture or a link, and says this instead.
#[tokio::test]
async fn another_website_may_link_to_the_screens_and_ask_for_nothing_else() {
    let (_dir, root) = screens();
    let app = served(Some(root));
    let cases = [
        ("same-origin", "cors", "/v1/books", 200),
        ("none", "navigate", "/v1/books", 200),
        ("cross-site", "no-cors", "/v1/books", 403),
        ("same-site", "no-cors", "/v1/books", 403),
        ("cross-site", "navigate", "/v1/books", 403),
        ("cross-site", "no-cors", "/", 403),
        ("cross-site", "navigate", "/", 200),
    ];
    for (site, mode, path, status) in cases {
        let headers = [
            ("host", OURS),
            ("sec-fetch-site", site),
            ("sec-fetch-mode", mode),
        ];
        let answer = ask(&app, Method::GET, path, &headers).await;
        assert_eq!(answer.status.as_u16(), status, "{site} {mode} {path}");
    }
}

#[tokio::test]
async fn the_files_of_the_screens_are_served() {
    let (_dir, root) = screens();
    let app = served(Some(root));
    let home = get(&app, "/").await;
    assert_eq!(home.body, b"<p>home</p>");
    assert_eq!(
        home.headers[header::CONTENT_TYPE],
        "text/html; charset=utf-8"
    );
    assert_guarded(&home);
    let wasm = get(&app, "/assets/app.wasm").await;
    assert_eq!(wasm.headers[header::CONTENT_TYPE], "application/wasm");
    for path in ["/nothing", "/assets", "/v1/nothing", "/v1"] {
        assert_eq!(get(&app, path).await.json()["code"], "not-found", "{path}");
    }
    let posted = ask(&app, Method::POST, "/", &[("host", OURS)]).await;
    assert_eq!(posted.status.as_u16(), 404);
}

#[cfg(unix)]
#[tokio::test]
async fn no_path_leaves_the_folder_of_the_screens() {
    let (dir, root) = screens();
    let link = root.join("way-out");
    std::os::unix::fs::symlink(dir.path().join("secret"), link).expect("a link");
    let app = served(Some(root));
    let secret = dir.path().join("secret");
    let whole = format!("/{}", secret.display());
    let paths = [
        "/../secret",
        "/%2e%2e/secret",
        "/way-out",
        "/.hidden",
        &whole,
    ];
    for path in paths {
        assert_eq!(get(&app, path).await.status.as_u16(), 404, "{path}");
    }
}

#[tokio::test]
async fn missing_screens_are_said_clearly() {
    let (dir, _) = screens();
    for folder in [None, Some(dir.path().join("not-built"))] {
        let app = served(folder);
        let home = get(&app, "/").await;
        assert_eq!(home.status.as_u16(), 503);
        assert_eq!(home.json()["code"], "unavailable");
        let why = home.json()["message"].to_string();
        assert!(
            why.contains("screens") && !why.contains("not-built"),
            "{why}"
        );
        assert_eq!(get(&app, "/v1/books").await.status.as_u16(), 200);
    }
}
