use std::env;
use std::net::{SocketAddr, TcpListener};

use axum::extract::connect_info::ConnectInfo;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use real_ip::{request_snapshot, resolve_real_ip, wants_html, RequestSnapshot};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "real_ip=info,tower_http=info".into()),
        )
        .init();

    let addr = listen_addr();
    let listener = TcpListener::bind(addr).expect("bind listener");
    listener
        .set_nonblocking(true)
        .expect("set listener nonblocking");

    let listener = tokio::net::TcpListener::from_std(listener).expect("tokio listener");
    let local_addr = listener.local_addr().expect("local addr");

    eprintln!("listening on http://{local_addr}");

    axum::serve(
        listener,
        app().into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .expect("serve real-ip");
}

fn app() -> Router {
    Router::new()
        .route("/", get(index))
        .route("/ip", get(text_ip))
        .route("/ua", get(user_agent))
        .route("/lang", get(language))
        .route("/encoding", get(encoding))
        .route("/mime", get(mime))
        .route("/forwarded", get(forwarded))
        .route("/all", get(all_text))
        .route("/all.json", get(all_json))
        .route("/json", get(json_ip))
        .route("/health", get(health))
}

async fn index(ConnectInfo(peer): ConnectInfo<SocketAddr>, headers: HeaderMap) -> Response {
    if wants_html(&headers) {
        return match request_snapshot(&headers, Some(peer)) {
            Some(snapshot) => Html(render_index(&snapshot)).into_response(),
            None => (StatusCode::BAD_REQUEST, "real ip not found\n").into_response(),
        };
    }

    text_ip(ConnectInfo(peer), headers).await
}

async fn text_ip(ConnectInfo(peer): ConnectInfo<SocketAddr>, headers: HeaderMap) -> Response {
    match resolve_real_ip(&headers, Some(peer)) {
        Some(real_ip) => text_line(real_ip.ip.to_string()),
        None => (StatusCode::BAD_REQUEST, "real ip not found\n").into_response(),
    }
}

async fn json_ip(ConnectInfo(peer): ConnectInfo<SocketAddr>, headers: HeaderMap) -> Response {
    match resolve_real_ip(&headers, Some(peer)) {
        Some(real_ip) => Json(real_ip).into_response(),
        None => (StatusCode::BAD_REQUEST, "real ip not found\n").into_response(),
    }
}

async fn all_json(ConnectInfo(peer): ConnectInfo<SocketAddr>, headers: HeaderMap) -> Response {
    match request_snapshot(&headers, Some(peer)) {
        Some(snapshot) => Json(snapshot).into_response(),
        None => (StatusCode::BAD_REQUEST, "real ip not found\n").into_response(),
    }
}

async fn all_text(ConnectInfo(peer): ConnectInfo<SocketAddr>, headers: HeaderMap) -> Response {
    match request_snapshot(&headers, Some(peer)) {
        Some(snapshot) => text_line(render_all_text(&snapshot)),
        None => (StatusCode::BAD_REQUEST, "real ip not found\n").into_response(),
    }
}

async fn user_agent(headers: HeaderMap) -> Response {
    text_line(header_or_empty(&headers, "user-agent"))
}

async fn language(headers: HeaderMap) -> Response {
    text_line(header_or_empty(&headers, "accept-language"))
}

async fn encoding(headers: HeaderMap) -> Response {
    text_line(header_or_empty(&headers, "accept-encoding"))
}

async fn mime(headers: HeaderMap) -> Response {
    text_line(header_or_empty(&headers, "accept"))
}

async fn forwarded(headers: HeaderMap) -> Response {
    text_line(header_or_empty(&headers, "x-forwarded-for"))
}

async fn health() -> &'static str {
    "ok\n"
}

fn listen_addr() -> SocketAddr {
    let host = env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_owned());
    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_owned());
    let addr = format!("{host}:{port}");

    addr.parse().expect("valid HOST and PORT")
}

fn header_or_empty(headers: &HeaderMap, name: &str) -> String {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .to_owned()
}

fn text_line(value: String) -> Response {
    format!("{value}\n").into_response()
}

fn render_all_text(snapshot: &RequestSnapshot) -> String {
    format!(
        "ip_addr: {}\nuser_agent: {}\nlanguage: {}\nencoding: {}\nmime: {}\nforwarded: {}",
        snapshot.ip,
        snapshot.user_agent.as_deref().unwrap_or(""),
        snapshot.language.as_deref().unwrap_or(""),
        snapshot.encoding.as_deref().unwrap_or(""),
        snapshot.mime.as_deref().unwrap_or(""),
        snapshot.forwarded.as_deref().unwrap_or("")
    )
}

fn render_index(snapshot: &RequestSnapshot) -> String {
    let all = render_all_text(snapshot);

    format!(
        r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>real-ip</title>
  <style>
    body {{ max-width: 760px; margin: 40px auto; padding: 0 16px; font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; line-height: 1.5; color: #111; }}
    h1 {{ font-size: 28px; margin-bottom: 8px; }}
    code, pre {{ background: #f5f5f5; border: 1px solid #ddd; border-radius: 6px; }}
    code {{ padding: 2px 5px; }}
    pre {{ padding: 12px; overflow-x: auto; }}
    table {{ width: 100%; border-collapse: collapse; margin-top: 20px; }}
    td {{ border-top: 1px solid #ddd; padding: 8px 4px; vertical-align: top; }}
    td:first-child {{ width: 140px; font-weight: 700; }}
    a {{ color: #0645ad; }}
  </style>
</head>
<body>
  <h1>{ip}</h1>
  <p>Command line: <code>curl {host}/ip</code></p>
  <table>
    <tbody>
      <tr><td>IP Address</td><td>{ip}</td></tr>
      <tr><td>User Agent</td><td>{ua}</td></tr>
      <tr><td>Language</td><td>{lang}</td></tr>
      <tr><td>Encoding</td><td>{enc}</td></tr>
      <tr><td>MIME Type</td><td>{mime}</td></tr>
      <tr><td>Forwarded</td><td>{fwd}</td></tr>
    </tbody>
  </table>
  <h2>Endpoints</h2>
  <pre>{endpoints}</pre>
  <h2>All</h2>
  <pre>{all}</pre>
</body>
</html>
"#,
        ip = snapshot.ip,
        host = "https://real-ip.linran.top",
        ua = escape_html(snapshot.user_agent.as_deref().unwrap_or("")),
        lang = escape_html(snapshot.language.as_deref().unwrap_or("")),
        enc = escape_html(snapshot.encoding.as_deref().unwrap_or("")),
        mime = escape_html(snapshot.mime.as_deref().unwrap_or("")),
        fwd = escape_html(snapshot.forwarded.as_deref().unwrap_or("")),
        endpoints = "/ip\n/ua\n/lang\n/encoding\n/mime\n/forwarded\n/all\n/all.json",
        all = escape_html(&all)
    )
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
