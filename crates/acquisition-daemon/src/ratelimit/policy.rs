//! The header contract's wire half (N5): GGG's `X-Rate-Limit-*` and
//! `Retry-After` headers read off an HTTP header map into the pacing
//! crate's policies and holds, and the header snapshots kept for logs, job
//! payloads and the dashboard. The grammar that reads a string is the
//! pacing crate's (`acquisition-pacing`, `policy.rs`).
//!
//! Rulings: `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.

use super::*;

/// [`Policy::parse`] over an HTTP header map: `Policy::from_headers`,
/// where this trait is in scope.
pub trait PolicyFromHeaders {
    fn from_headers(headers: &http::header::HeaderMap) -> Result<Policy, PolicyParseError>;
}

impl PolicyFromHeaders for Policy {
    fn from_headers(headers: &http::header::HeaderMap) -> Result<Policy, PolicyParseError> {
        Policy::parse(|name| {
            headers
                .get(name)
                .and_then(|v| v.to_str().ok())
                .map(str::to_string)
        })
    }
}

pub fn retry_after_from_headers(headers: &http::header::HeaderMap) -> RetryAfter {
    parse_retry_after(|name| {
        headers.get(name).map(|value| {
            value
                .to_str()
                .map(str::to_string)
                .unwrap_or_else(|_| UNREADABLE.into())
        })
    })
}

/// The response headers worth keeping from a non-2xx: everything the rate
/// snapshot keeps plus the ones that say *who* answered (Cloudflare or the
/// origin) and *what* it sent. A HEAD has no body, so for a HEAD these
/// headers are the only evidence a failure leaves. Never `set-cookie`.
/// A 3xx's `location` is kept with its query and fragment reduced (C130).
/// A header sent twice is kept as its first field, as
/// [`rate_limit_snapshot`] keeps it.
pub fn response_headers_snapshot(headers: &http::header::HeaderMap) -> serde_json::Value {
    const KEEP: &[&str] = &[
        "location",
        "retry-after",
        "cf-ray",
        "cf-cache-status",
        "cf-mitigated",
        "content-type",
        "content-length",
        "server",
        "date",
        "www-authenticate",
        "x-request-id",
    ];
    let mut map = serde_json::Map::new();
    for key in headers.keys() {
        let name = key.as_str();
        let Some(value) = headers.get(key) else {
            continue;
        };
        if name.starts_with("x-rate-limit") || KEEP.contains(&name) {
            let value = match value.to_str() {
                Err(_) => UNREADABLE.to_string(),
                Ok(value) if name == "location" => redacted_location(value),
                Ok(value) => value.to_string(),
            };
            map.insert(name.into(), value.into());
        }
    }
    serde_json::Value::Object(map)
}

/// The longest origin and path a redacted `Location` keeps, in
/// characters, before it is cut with a mark. A host is at most 253
/// characters, and a login or challenge page's origin and path fits well
/// inside 512 with room for a long path; past that, more of it says
/// nothing a reader needs, and the journal line and the failure text stay
/// bounded whatever a server sends.
pub(crate) const LOCATION_CHARS: usize = 512;

/// A `Location` as the daemon may record or report it (C130): the target
/// is shown only redacted, wherever it lands — the journal's header
/// snapshot, a job's failure, a token request's refusal. Every form is
/// resolved the way a client would resolve it, against an `https` base,
/// so a scheme-relative `//host/…` and an absolute URL meet the same
/// parser. What is kept is the origin (scheme, host, port) and the path,
/// cut at [`LOCATION_CHARS`]; user information is dropped, and a query or
/// a fragment, where a code or a token can ride, is replaced by a mark
/// that says one was there. A scheme with no host (`data:`, `mailto:`,
/// `urn:`) carries its content where a host would be, so it is shown as
/// the scheme and a mark. A scheme-relative reference keeps its leading
/// `//`, a path-relative one is the path it resolves to from the root,
/// and one the parser refuses is a mark alone.
pub(crate) fn redacted_location(location: &str) -> String {
    const BASES: [&str; 2] = ["https://a.invalid/", "https://b.invalid/"];
    let resolved = BASES.map(|base| {
        url::Url::parse(base)
            .and_then(|base| base.join(location))
            .ok()
    });
    let [Some(url), Some(other)] = resolved else {
        return "<unreadable location>".into();
    };
    // Against two bases a relative reference takes each base's host; one
    // that names its own host (absolute or scheme-relative) keeps it.
    let names_host = url.host_str() == other.host_str();
    let absolute = url::Url::parse(location).is_ok();
    let origin = match (url.host_str(), names_host) {
        (None, _) => return format!("{}:…", url.scheme()),
        (Some(host), true) => {
            let port = url
                .port()
                .map(|port| format!(":{port}"))
                .unwrap_or_default();
            let scheme = if absolute {
                format!("{}:", url.scheme())
            } else {
                String::new()
            };
            format!("{scheme}//{host}{port}")
        }
        (Some(_), false) => String::new(),
    };
    let mut kept = format!("{origin}{}", url.path());
    if kept.chars().count() > LOCATION_CHARS {
        kept = kept.chars().take(LOCATION_CHARS).collect();
        kept.push('…');
    }
    if url.query().is_some() {
        kept.push_str("?…");
    }
    if url.fragment().is_some() {
        kept.push_str("#…");
    }
    kept
}

/// What stands for a 3xx's body wherever a caller would show one (C130):
/// where it pointed, redacted. The body itself is never kept.
pub(crate) fn redirect_evidence(headers: &http::header::HeaderMap) -> String {
    let target = match headers.get(http::header::LOCATION).map(|v| v.to_str()) {
        Some(Ok(location)) => redacted_location(location),
        Some(Err(_)) => "<non-utf8>".into(),
        None => "no location".into(),
    };
    format!("<a redirect's body is not kept; it pointed to {target}>")
}

/// The `X-Rate-Limit-*` (+ `Retry-After`) headers as a JSON object, raw:
/// for the journal, job payloads and the dashboard. A log line renders
/// it through [`rate_words`]. A header sent twice is kept as its first
/// field, the one every reader of the answer reads ([`Policy::from_headers`],
/// [`retry_after_from_headers`]: `HeaderMap::get`), so the journal holds
/// what the daemon heard.
pub fn rate_limit_snapshot(headers: &http::header::HeaderMap) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for name in headers.keys() {
        let key = name.as_str();
        if (key.starts_with("x-rate-limit") || key == "retry-after")
            && let Some(value) = headers.get(name)
        {
            map.insert(key.into(), value.to_str().unwrap_or(UNREADABLE).into());
        }
    }
    serde_json::Value::Object(map)
}
