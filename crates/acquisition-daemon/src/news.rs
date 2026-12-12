//! The daemon's news: its log file and its recent-errors ring, each with
//! one owner. A [`News`] is made before the rails, the ladder and the
//! daemon, and each is handed the one `Arc` at construction, so each says
//! what it makes (a closure made, closed again or ended, a halt, a file
//! that failed to write) where it makes it, in the order it happened,
//! and no caller has a queue to drain.
//!
//! Its two locks are innermost: a caller under any other lock (the
//! daemon's `shared`, the limiter's, the ladder's or the rails' `state`)
//! may say news, since saying it takes only the ring's lock and then the
//! log's, never both at once, and neither is held while anything else is
//! taken.
//!
//! Rulings: `decisions/daemon.md`; the cross-cutting ones are `AGENTS.md`'s.

use std::collections::VecDeque;
use std::io::Write as _;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use crate::ratelimit::Clock;

/// How many errors the ring keeps, newest last.
const ERROR_HISTORY: usize = 50;

/// See the module doc.
pub(crate) struct News {
    log: Mutex<std::fs::File>,
    /// Recent errors for the dashboard, newest last (bounded ring). Every
    /// entry is also in the log; this is the structured, queryable subset.
    errors: Mutex<VecDeque<(Instant, String)>>,
    /// Stamps a line's uptime and an error's time.
    clock: Arc<dyn Clock>,
    /// The instant a line's uptime counts from: the daemon's start.
    started: Instant,
}

impl News {
    /// The news over `log`, a file open for appending, its uptime
    /// counted from now on `clock`.
    pub(crate) fn new(log: std::fs::File, clock: Arc<dyn Clock>) -> Arc<News> {
        Arc::new(News {
            log: Mutex::new(log),
            errors: Mutex::new(VecDeque::new()),
            started: clock.now(),
            clock,
        })
    }

    /// The news over a file of its own that no one reads, on `clock`: a
    /// component test's that reads only the ring ([`News::said`]).
    #[cfg(test)]
    pub(crate) fn scratch(clock: Arc<dyn Clock>) -> Arc<News> {
        News::new(tempfile::tempfile().expect("a scratch log opens"), clock)
    }

    /// The clock the news is stamped on.
    pub(crate) fn clock(&self) -> &Arc<dyn Clock> {
        &self.clock
    }

    /// The instant a line's uptime counts from.
    pub(crate) fn started(&self) -> Instant {
        self.started
    }

    /// One line in the log, stamped with the uptime. Takes only the
    /// log's lock.
    pub(crate) fn log(&self, line: &str) {
        let uptime = self
            .clock
            .now()
            .saturating_duration_since(self.started)
            .as_secs();
        let log = self.log.lock().unwrap();
        write_log_line(&log, Some(uptime), line);
    }

    /// An error: kept in the ring, then logged. Takes the ring's lock,
    /// releases it, then takes the log's.
    pub(crate) fn error(&self, line: &str) {
        let now = self.clock.now();
        {
            let mut errors = self.errors.lock().unwrap();
            if errors.len() >= ERROR_HISTORY {
                errors.pop_front();
            }
            errors.push_back((now, line.to_string()));
        }
        self.log(line);
    }

    /// The ring as it stands, oldest first: the dashboard's errors.
    pub(crate) fn errors(&self) -> Vec<(Instant, String)> {
        self.errors.lock().unwrap().iter().cloned().collect()
    }

    /// The ring's lines, oldest first: what a component test reads of
    /// what was said.
    #[cfg(test)]
    pub(crate) fn said(&self) -> Vec<String> {
        self.errors().into_iter().map(|(_, line)| line).collect()
    }
}

/// The one function that writes a line to the daemon's log, with
/// its uptime stamp when the daemon has one (a line before it is built, a
/// startup refusal, has none). Every writer calls it: [`News::log`]
/// and so every error, the exit that ends at once and the panic
/// hook through their clones of the file, and the startup lines.
///
/// The guarantee is that no token reaches the log, and it has two halves.
/// What the daemon holds: every token is an [`crate::auth::Secret`], whose text
/// no code outside `auth.rs` reads and whose formatting is a placeholder.
/// What it receives: a line's words are values the daemon chose or parsed
/// into its own types, never upstream text judged safe by its shape (a
/// token can be a lowercase word, a string of digits, or sit in a
/// header).
/// - A rate line (`ratelimit::rate_words`) is the windows the limiter
///   parsed, each rule by its label (`ratelimit::rule_label`: `Ip`,
///   `Account`, `Client`, else "a rule outside GGG's"), and a
///   `Retry-After` as its seconds or named as malformed, negative or over
///   the cap. A policy is never named; a line names the route the daemon
///   keys it on. The parser's own words name rules the same way.
/// - An OAuth `error` is one of RFC 6749's codes
///   (`auth::oauth_error_words`), else "an error code outside OAuth's".
/// - A token endpoint's refusal body is its OAuth code or "an unreadable
///   body", and a grant that does not parse "a malformed body"; an API
///   failure's body is GGG's numeric error code or its size, and a 2xx
///   that is not JSON serde's category and position.
///
/// What is kept raw, as GGG's contract evidence: each send's rate
/// snapshot and a non-2xx's response-header snapshot in the journal
/// (`rails::SendReport`), and an API 2xx's body with
/// its rate snapshot in the job's payload. A token endpoint's body is
/// kept nowhere. Kept in the words: the account names and uuids (the
/// diagnosis redacts them), a job's kind and params (client text, which
/// C7 keeps free of secrets), the OS keyring's and the transport's own
/// error words, and C130's redirect target with its query redacted (a
/// ruling's words). A type guards what is held; text received goes
/// around it, so this rule is the second half until #132 types it too.
/// A write that fails is dropped: the log is a
/// diagnostic, and the caller may be the thread that ends the process.
pub(crate) fn write_log_line(log: &std::fs::File, uptime: Option<u64>, line: &str) {
    let mut log = log;
    let _ = match uptime {
        Some(uptime) => writeln!(log, "[{uptime:>5}s] {line}"),
        None => writeln!(log, "{line}"),
    };
}
