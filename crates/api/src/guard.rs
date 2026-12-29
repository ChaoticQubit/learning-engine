use axum::extract::{Request, State};
use axum::http::header::{self, HeaderName};
use axum::http::{HeaderMap, HeaderValue, StatusCode, Uri};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use contract::Code;

use crate::error::ApiError;

const POLICY: &str = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; \
    img-src 'self' blob:; object-src 'none'; base-uri 'self'; form-action 'self'; frame-src 'none'; \
    frame-ancestors 'none'";
const RESOURCE_POLICY: HeaderName = HeaderName::from_static("cross-origin-resource-policy");

/// Keeps other websites that are open in the same browser away from the app,
/// and tells the browser how little a page of it may do.
pub(crate) async fn guard(State(port): State<u16>, request: Request, next: Next) -> Response {
    let headers = request.headers();
    let is_ours = names_us(headers, port) && !is_from_another_site(headers, request.uri());
    let mut response = if is_ours {
        next.run(request).await
    } else {
        let why = "this request comes from somewhere else";
        ApiError::new(StatusCode::FORBIDDEN, Code::NotAllowed, why).into_response()
    };
    let headers = response.headers_mut();
    for (name, value) in page_headers() {
        headers.insert(name, HeaderValue::from_static(value));
    }
    response
}

fn page_headers() -> [(HeaderName, &'static str); 4] {
    [
        (header::CONTENT_SECURITY_POLICY, POLICY),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::REFERRER_POLICY, "no-referrer"),
        (RESOURCE_POLICY, "same-origin"),
    ]
}

/// One `host` that names this program, and no `origin` but its own.
fn names_us(headers: &HeaderMap, port: u16) -> bool {
    let names = [format!("127.0.0.1:{port}"), format!("localhost:{port}")];
    let is_name = |text: &str| names.iter().any(|name| name == text);
    let mut hosts = headers.get_all(header::HOST).iter();
    let host = hosts.next().and_then(|host| host.to_str().ok());
    let mut origins = headers.get_all(header::ORIGIN).iter();
    host.is_some_and(is_name)
        && hosts.next().is_none()
        && origins.all(|origin| {
            let origin = origin.to_str().ok();
            origin
                .and_then(|origin| origin.strip_prefix("http://"))
                .is_some_and(is_name)
        })
}

/// What a browser says about a request that another website caused, also where
/// it sends no `origin`. A link to the screens is let through.
fn is_from_another_site(headers: &HeaderMap, uri: &Uri) -> bool {
    let says = |name: &str, value: &str| headers.get(name).is_some_and(|said| said == value);
    let is_known = headers.contains_key("sec-fetch-site");
    let is_own = says("sec-fetch-site", "same-origin") || says("sec-fetch-site", "none");
    let is_link = says("sec-fetch-mode", "navigate") && !uri.path().starts_with("/v1");
    is_known && !is_own && !is_link
}
