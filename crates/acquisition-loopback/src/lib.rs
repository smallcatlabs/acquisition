//! The loopback listener a page is served on, its guard held once (C207,
//! one guard in a crate of its own): the bind, the per-launch token, the
//! guard before every route with every header it sets, the content
//! policy, the plain refusals, the browser opener and the browsers a
//! page can be opened in as an app window. No page and no
//! route is here: the frontend that serves hands in its routes and says
//! when the serving ends.
//!
//! The token and the guard are held by what a frontend cannot write, not
//! by its care. [`bind`] gives a [`Listener`] whose socket stays the
//! crate's; its [`Routes`] mounts every path under the token; and
//! [`Routes::guarded`] gives a [`Guarded`] that can only be served. No
//! `axum::Router` comes out at any step, since axum's layer does not
//! reach a route added after it: through this crate there is no route
//! outside the token and no listener served without the guard. A check
//! the frontend had to repeat, each route formatted with the token, would
//! leave a test here pinning only what the test mounted.
//!
//! Rulings: `decisions/frontends.md`; the cross-cutting ones are `AGENTS.md`'s.
//!
//! # As built
//!
//! - **C138, the listener.** [`bind`] takes the port and mints the
//!   token; the token is every route's first path segment
//!   ([`Routes::route`]), so a request without it meets no route and the
//!   fallback refuses it; the guard
//!   compares the Host header with the bound address and an Origin, where
//!   one is sent, with the listener's own, before any route runs; no
//!   response carries an `Access-Control-*` header. Every response says
//!   `Referrer-Policy: same-origin`: a request a page makes of another
//!   host carries no referrer, so the token never reaches it, while a
//!   form posted to the listener itself carries its real Origin — under
//!   `no-referrer` the Fetch standard serialises a POST's Origin as
//!   `null`, which the guard refuses. A content policy admits images from
//!   GGG's CDN alone (C140) and scripts and styles from the listener
//!   alone. What a frontend's routes mutate, and by which method, is that
//!   frontend's.

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use axum::Router;
use axum::extract::{Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::MethodRouter;
use tokio::net::TcpListener;

/// The content policy every response carries: the server's own scripts
/// and styles, images from GGG's CDN alone (C140), no frame, no other
/// form target.
const POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; connect-src 'self'; img-src https://web.poecdn.com; form-action 'self'; frame-ancestors 'none'; base-uri 'none'";

/// What a bound listener answers as, which the guard holds each request
/// to: its Host and its Origin.
#[derive(Clone)]
struct Own {
    host: String,
    origin: String,
}

/// A listener bound on 127.0.0.1 and not yet served. [`bind`] alone makes
/// one, so its token is a minted one and its Host and Origin are the
/// bound address's.
pub struct Listener {
    socket: TcpListener,
    own: Own,
    token: String,
}

impl Listener {
    /// The token every link and form action of a page carries.
    pub fn token(&self) -> &str {
        &self.token
    }

    /// The address a browser is sent to: the listener's root under the
    /// token.
    pub fn url(&self) -> String {
        format!("{}/{}/", self.own.origin, self.token)
    }

    /// The listener's routes, none yet.
    pub fn routes<S>(self) -> Routes<S>
    where
        S: Clone + Send + Sync + 'static,
    {
        Routes {
            listener: self,
            router: Router::new(),
        }
    }
}

/// Bind 127.0.0.1 on a port the system picks, and mint the launch's
/// token (C138).
pub async fn bind() -> Result<Listener> {
    let socket = TcpListener::bind(("127.0.0.1", 0)).await?;
    // read back from the socket: the address printed, and the one the
    // guard answers as, is the one bound
    let at = socket.local_addr()?;
    Ok(Listener {
        socket,
        own: Own {
            host: at.to_string(),
            origin: format!("http://{at}"),
        },
        token: mint()?,
    })
}

/// A per-launch token: 128 random bits, as hex.
fn mint() -> Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|e| anyhow::anyhow!("no randomness for the token: {e}"))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// A frontend's routes as it mounts them, each under the token. The
/// router inside is never given out.
pub struct Routes<S> {
    listener: Listener,
    router: Router<S>,
}

impl<S> Routes<S>
where
    S: Clone + Send + Sync + 'static,
{
    /// Mount `handler` at `path` under the token. A `path` is written in
    /// the frontend's source and begins with `/`: one that does not would
    /// run on from the token inside its segment, and panics here.
    pub fn route(mut self, path: &str, handler: MethodRouter<S>) -> Self {
        assert!(
            path.starts_with('/'),
            "a route's path begins with /: {path:?}"
        );
        let under = format!("/{}{path}", self.listener.token);
        self.router = self.router.route(&under, handler);
        self
    }

    /// `step`, with `state`, runs before each route mounted so far, after
    /// the guard: not before one mounted later, nor before the refusal of
    /// a path no route holds.
    pub fn route_layer<T, F, Fut>(mut self, state: T, step: F) -> Self
    where
        T: Clone + Send + Sync + 'static,
        F: Fn(State<T>, Request, Next) -> Fut + Clone + Send + Sync + 'static,
        Fut: Future<Output = Response> + Send + 'static,
    {
        self.router = self
            .router
            .route_layer(middleware::from_fn_with_state(state, step));
        self
    }

    /// The routes behind the guard, over `state`: a path none of them
    /// holds is refused, and the guard stands before every one of them and
    /// before that refusal.
    pub fn guarded(self, state: S) -> Guarded {
        let Listener { socket, own, .. } = self.listener;
        let app = self
            .router
            .fallback(no_such_page)
            .layer(middleware::from_fn_with_state(Arc::new(own), guard))
            .with_state(state);
        Guarded { socket, app }
    }
}

/// A listener with its routes behind the guard. Serving it is all that
/// can be done with it.
pub struct Guarded {
    socket: TcpListener,
    app: Router,
}

impl Guarded {
    /// Serve until `ended` resolves, then finish the requests under way.
    pub async fn serve<F>(self, ended: F) -> std::io::Result<()>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        axum::serve(self.socket, self.app)
            .with_graceful_shutdown(ended)
            .await
    }
}

/// C138, before any route: the Host must be the bound address and an
/// Origin, where one is sent, the server's own. Every response then
/// carries the referrer and content policies, and no CORS header.
async fn guard(State(own): State<Arc<Own>>, request: Request, next: Next) -> Response {
    // read in a block of its own: a borrow of the request (whose body is
    // not `Sync`) held across the await would make the guard's future
    // not `Send`
    let (host, origin) = {
        let said = |name: header::HeaderName| {
            request
                .headers()
                .get(name)
                .map(|v| v.to_str().unwrap_or("\u{fffd}").to_string())
        };
        (said(header::HOST), said(header::ORIGIN))
    };
    let mut response = if host.as_deref() != Some(own.host.as_str()) {
        refused(
            StatusCode::FORBIDDEN,
            &format!(
                "refused: this server answers only at {}, the address it printed",
                own.origin
            ),
        )
    } else if origin.is_some_and(|o| o != own.origin) {
        refused(
            StatusCode::FORBIDDEN,
            "refused: a page of another site sent this request",
        )
    } else {
        next.run(request).await
    };
    let headers = response.headers_mut();
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("same-origin"),
    );
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(POLICY),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

/// A refusal in plain text: `words` and a newline.
pub fn refused(status: StatusCode, words: &str) -> Response {
    (
        status,
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        format!("{words}\n"),
    )
        .into_response()
}

/// A path no route holds — a request without the token among them.
async fn no_such_page() -> Response {
    refused(StatusCode::NOT_FOUND, "no such page")
}

/// Hand `url` to the system's opener for the user's default browser, the
/// command [`browser_opener`] gives for this system: whether the opener
/// started. `true` says the address was handed on, never that a page
/// opened: an opener can start where no browser can, as in a session with
/// no desktop, so a caller prints the address before it calls and says it
/// asked, not that the page is open.
pub fn open_browser(url: &str) -> bool {
    browser_opener(std::env::consts::OS, url)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .is_ok()
}

/// The command that opens `url` in the default browser on `os`, named as
/// [`std::env::consts::OS`] names it: `open` on macOS, `rundll32
/// url.dll,FileProtocolHandler` on Windows, and `xdg-open` everywhere
/// else. Each is a program handed the address as its last argument, with
/// no shell between, so the program receives an `&` in a query, a `#`
/// fragment, a `%` or a `^` as written: on Windows `cmd /c start` would
/// end the command at the `&`. On Windows the program's command line is
/// the arguments joined, an argument quoted only where it holds a space
/// or a tab, which a percent-encoded address never does.
pub fn browser_opener(os: &str, url: &str) -> std::process::Command {
    let mut command = match os {
        "macos" => std::process::Command::new("open"),
        "windows" => {
            let mut command = std::process::Command::new("rundll32");
            command.arg("url.dll,FileProtocolHandler");
            command
        }
        _ => std::process::Command::new("xdg-open"),
    };
    command.arg(url);
    command
}

/// The Chromium-family browsers known by where they install, in the
/// order they are tried: macOS's Chrome and Brave; the Linux paths the
/// hosted Ubuntu image installs (`/usr/bin/google-chrome`, and
/// `/usr/bin/chromium` linked to its Chromium), then Brave's own binary
/// where its Linux package puts it; on Windows, Chrome and Edge under
/// `Program Files` and `Program Files (x86)`, read from the environment's
/// own names for those folders. The desktop program opens its window in
/// the first that exists, and the test harness drives the same one
/// headless.
///
/// Brave on Linux is `/opt/brave.com/brave/brave`, never the
/// `/usr/bin/brave-browser` on the PATH: that one is a script which
/// starts the binary as a child, so ending the process spawned ends the
/// script and leaves the browser running, and a program that
/// waits on its browser would end while the window stands.
pub fn known_browsers() -> Vec<PathBuf> {
    let mut known: Vec<PathBuf> = vec![
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome".into(),
        "/Applications/Brave Browser.app/Contents/MacOS/Brave Browser".into(),
    ];
    if let Some(home) = std::env::var_os("HOME") {
        known.push(
            PathBuf::from(home).join("Applications/Brave Browser.app/Contents/MacOS/Brave Browser"),
        );
    }
    known.push("/usr/bin/google-chrome".into());
    known.push("/usr/bin/chromium".into());
    known.push("/opt/brave.com/brave/brave".into());
    for folder in ["ProgramFiles", "ProgramFiles(x86)"] {
        if let Some(dir) = std::env::var_os(folder) {
            let dir = PathBuf::from(dir);
            known.push(dir.join(r"Google\Chrome\Application\chrome.exe"));
            known.push(dir.join(r"Microsoft\Edge\Application\msedge.exe"));
        }
    }
    known
}
