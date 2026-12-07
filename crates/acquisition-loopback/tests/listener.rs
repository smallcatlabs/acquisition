//! C138 (the listener) held in the crate that holds its guard (C207, one
//! guard): a listener serving routes of the test's own, no frontend's
//! page, asked over a plain socket.

use std::net::SocketAddr;

use axum::routing::get;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;

const PAGE: &str = "a route of the test's own";

/// The headers every answer carries, whole: the policy a frontend's page
/// runs under.
const CARRIED: [(&str, &str); 4] = [
    (
        "content-security-policy",
        "default-src 'none'; script-src 'self'; style-src 'self'; connect-src 'self'; img-src https://web.poecdn.com; form-action 'self'; frame-ancestors 'none'; base-uri 'none'",
    ),
    ("referrer-policy", "same-origin"),
    ("x-content-type-options", "nosniff"),
    ("cache-control", "no-store"),
];

/// A request to the listener: its method, path, Host and other headers,
/// and the status it is answered with.
type Case<'a> = (&'a str, &'a str, &'a str, &'a [(&'a str, &'a str)], u16);

/// One answer: its status, its headers' names lowercased, its body.
struct Reply {
    status: u16,
    headers: Vec<(String, String)>,
    body: String,
}

/// One request on a connection of its own, as written: `host` is the Host
/// header's value, and `headers` the others.
async fn ask(
    at: SocketAddr,
    method: &str,
    path: &str,
    host: &str,
    headers: &[(&str, &str)],
) -> Reply {
    let mut request = format!("{method} {path} HTTP/1.1\r\nHost: {host}\r\n");
    for (name, value) in headers {
        request.push_str(&format!("{name}: {value}\r\n"));
    }
    request.push_str("Connection: close\r\n\r\n");
    let mut stream = TcpStream::connect(at).await.unwrap();
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut said = String::new();
    stream.read_to_string(&mut said).await.unwrap();
    let (head, body) = said.split_once("\r\n\r\n").unwrap();
    let mut lines = head.lines();
    let status = lines.next().unwrap().split(' ').nth(1).unwrap();
    Reply {
        status: status.parse().unwrap(),
        headers: lines
            .map(|line| {
                let (name, value) = line.split_once(':').unwrap();
                (name.to_ascii_lowercase(), value.trim().to_string())
            })
            .collect(),
        body: body.to_string(),
    }
}

/// C138: the listener is on 127.0.0.1 under a token of its launch, and a
/// route mounted through its builder stands under that token. Its own
/// Host, with no Origin or its own, reaches the route; the same path
/// without the token is no route's; another Host and another Origin
/// (`null` among them) are refused under the token too. Every answer, the
/// refusals among them, carries the content policy and the headers beside
/// it, and no CORS header.
#[tokio::test]
async fn c138_the_guard_refuses_another_host_origin_or_a_path_without_the_token() {
    let listener = acquisition_loopback::bind().await.unwrap();
    let token = listener.token().to_string();
    assert!(
        token.len() == 32 && token.chars().all(|c| c.is_ascii_hexdigit()),
        "{token}"
    );
    let other = acquisition_loopback::bind().await.unwrap();
    assert_ne!(other.token(), token, "each launch mints its own");
    drop(other);
    let url = listener.url();
    let at: SocketAddr = url
        .strip_prefix("http://")
        .and_then(|rest| rest.split_once('/'))
        .and_then(|(host, _)| host.parse().ok())
        .expect("the listener's address");
    assert_eq!(at.ip().to_string(), "127.0.0.1");
    assert_eq!(url, format!("http://{at}/{token}/"));

    let app = listener
        .routes::<()>()
        .route("/", get(|| async { PAGE }))
        .route("/page", get(|| async { PAGE }))
        .guarded(());
    tokio::spawn(app.serve(std::future::pending()));

    let host = at.to_string();
    let origin = format!("http://{at}");
    let root = format!("/{token}/");
    let page = format!("/{token}/page");
    let by_name = format!("localhost:{}", at.port());
    let tls = format!("https://{at}");
    let cut = format!("/{}/", &token[..31]);
    let none: &[(&str, &str)] = &[];
    let cases: [Case; 15] = [
        ("GET", &root, &host, none, 200),
        ("GET", &page, &host, none, 200),
        ("GET", &root, &host, &[("Origin", &origin)], 200),
        ("GET", &root, "evil.example", none, 403),
        ("GET", &root, &by_name, none, 403),
        (
            "GET",
            &root,
            &host,
            &[("Origin", "http://evil.example")],
            403,
        ),
        ("GET", &root, &host, &[("Origin", "null")], 403),
        ("GET", &root, &host, &[("Origin", &tls)], 403),
        ("GET", &page, "evil.example", none, 403),
        (
            "GET",
            &page,
            &host,
            &[("Origin", "http://evil.example")],
            403,
        ),
        ("GET", "/", &host, none, 404),
        ("GET", "/page", &host, none, 404),
        ("GET", &cut, &host, none, 404),
        (
            "GET",
            "/0123456789abcdef0123456789abcdef/",
            &host,
            none,
            404,
        ),
        // a preflight from another site's page, answered as any request
        // from it is
        (
            "OPTIONS",
            &root,
            &host,
            &[
                ("Origin", "http://evil.example"),
                ("Access-Control-Request-Method", "POST"),
            ],
            403,
        ),
    ];
    for (method, path, host, headers, status) in cases {
        let reply = ask(at, method, path, host, headers).await;
        let what = format!("{method} {path} host {host} {headers:?}");
        assert_eq!(reply.status, status, "{what}: {}", reply.body);
        assert_eq!(reply.body == PAGE, status == 200, "{what}: {}", reply.body);
        if status == 404 {
            assert_eq!(reply.body, "no such page\n", "{what}");
        }
        for (name, value) in CARRIED {
            assert!(
                reply.headers.iter().any(|(n, v)| n == name && v == value),
                "{what}: {name}: {:?}",
                reply.headers
            );
        }
        assert!(
            !reply
                .headers
                .iter()
                .any(|(n, _)| n.starts_with("access-control-")),
            "{what}: {:?}",
            reply.headers
        );
    }
}

/// The default browser is opened by a program handed the address whole,
/// as its last argument with no shell between, on each system: on
/// Windows not `cmd`'s `start`, which ends a command at an `&` (#408).
#[test]
fn the_default_browser_is_opened_by_a_program_handed_the_address_whole() {
    let url = "http://127.0.0.1:9/token/search?q=a%20b&league=Standard&x=^1#part";
    for (os, program, before) in [
        ("macos", "open", &[][..]),
        ("windows", "rundll32", &["url.dll,FileProtocolHandler"][..]),
        ("linux", "xdg-open", &[][..]),
        ("freebsd", "xdg-open", &[][..]),
    ] {
        let command = acquisition_loopback::browser_opener(os, url);
        let args: Vec<_> = command.get_args().collect();
        let mut expected: Vec<&std::ffi::OsStr> = before.iter().map(|a| a.as_ref()).collect();
        expected.push(url.as_ref());
        assert_eq!(command.get_program(), program, "{os}");
        assert_eq!(args, expected, "{os}");
    }
}

/// Brave on Linux is known as its binary, never as the script on the
/// PATH, which outlives the process spawned and ended (#322).
#[test]
fn brave_on_linux_is_known_as_its_binary_never_its_script() {
    let known = acquisition_loopback::known_browsers();
    assert!(known.contains(&"/opt/brave.com/brave/brave".into()));
    assert!(!known.contains(&"/usr/bin/brave-browser".into()));
}
