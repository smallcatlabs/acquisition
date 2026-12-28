//! `daemon status`'s text and the rails', the daemon log's path, and the remedy for a daemon of another build.

use acquisition_client::client::Client;
use acquisition_protocol::protocol::{Request, Response};
use acquisition_verbs::DaemonReport;

/// What a human does about a daemon this client will not use: a
/// mismatch of contract, artifact or provider is replaced by a job
/// command; a daemon on another world (C83) is never replaced — stop it,
/// or point this shell at its world.
pub(crate) fn mismatch_words(world_matches: bool) -> &'static str {
    if world_matches {
        "`acq daemon stop` stops it, a job command (`acq profile`, `acq refresh`) replaces it"
    } else {
        "a job command from this shell refuses it too (another world is never replaced) — `acq daemon stop` stops it, or point ACQ_STORE_DIR at its world"
    }
}

/// The log the running daemon opened, as it reports it (`daemon_status`,
/// C83) — never recomputed from this shell's environment, which may
/// differ from the daemon's.
pub(crate) async fn daemon_log_path(client: &mut Client) -> Option<String> {
    match client.request(&Request::DaemonStatus {}).await {
        Ok(Response::DaemonStatus { log, .. }) => log,
        _ => None,
    }
}

/// `daemon status`'s text: the daemon of this world in one of its four
/// observed states (C10, C45, C84, C86), as `acq daemon status` prints it
/// and as `acq diagnose` carries it.
pub(crate) fn daemon_text(report: &DaemonReport) -> String {
    let mut out = String::new();
    macro_rules! line {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    match report {
        DaemonReport::Absent { persisted, log } => {
            match persisted {
                None => line!("daemon is not running; no queue on disk"),
                Some(p) => line!(
                    "daemon is not running; on disk: {} waiting, {} recorded running, written {}",
                    p.waiting,
                    p.recorded_running,
                    acquisition_store::age::ago(acquisition_store::now(), p.written_at),
                ),
            }
            if let Some(log) = log {
                line!("last log: {}", log.display());
            }
        }
        DaemonReport::Incompatible(found) => {
            line!("{found} — running, not this client's");
            line!("socket: {}", found.socket());
            line!("next:   {}", mismatch_words(found.world_matches()));
        }
        // Something accepted and never answered (C86): a
        // state, like the others — not this verb's error.
        DaemonReport::Unresponsive(found) => line!("{found}"),
        DaemonReport::Running { status, identity } => {
            let found = identity;
            if let Response::DaemonStatus {
                pid,
                version,
                contract,
                provider,
                uptime_seconds,
                idle_shutdown_seconds,
                connections,
                jobs_waiting,
                jobs_running,
                policies_known,
                in_flight,
                rails,
                keyring,
                log,
            } = status.as_ref()
            {
                line!(
                    "daemon {version} (contract {contract}) pid {pid}, up {uptime_seconds}s, provider {provider}, idle exit after {idle_shutdown_seconds}s"
                );
                line!("world:  {}", found.world());
                match (found.artifact(), &found.verdict().artifact) {
                    (
                        Some(a),
                        acquisition_client::artifact::ArtifactVerdict::SameBytes { sibling },
                    ) => {
                        line!(
                            "acqd:   {} (sha256 {}) — the same artifact as this client's sibling {}, another copy",
                            a.file.path,
                            a.short_hash(),
                            sibling.path
                        )
                    }
                    (Some(a), _) => line!(
                        "acqd:   {} (sha256 {}) — this client's sibling, the file a job command would start",
                        a.file.path,
                        a.short_hash()
                    ),
                    (None, _) => line!("acqd:   not reported"),
                }
                line!(
                    "connections: {connections}  waiting: {jobs_waiting}  running: {jobs_running}  in flight: {in_flight}  policies learned: {policies_known} since this daemon started"
                );
                line!("socket: {}", found.socket());
                line!("log:    {}", log.as_deref().unwrap_or("not reported"));
                out.push_str(&rails_text(rails, acquisition_store::now()));
                match keyring.as_str() {
                    "ok" => {}
                    // no fault, so not in the warnings' capitals
                    "restoring" => line!("keyring: {}", crate::auth_cmd::RESTORING),
                    _ => line!("KEYRING: {keyring} — a rotated refresh token may be memory-only"),
                }
                if let Some(cause) = &rails.refresh_failed {
                    line!("REFRESH DISABLED: {cause}");
                    line!("        re-login with `acq auth`");
                }
            }
        }
    }
    out
}

/// `daemon status`'s line for a daemon that has begun to exit (C133).
const STOPPING: &str = "STOPPING: this daemon has begun to exit; it sends nothing new and refuses new work until it is gone, and then a job command that may start a daemon starts a new one";

/// The daemon's rails as `daemon status` prints them. The sends are this
/// daemon's lifetime's, never persisted, while the journal beside them
/// spans lifetimes (C146); a journal that was not written is named by its
/// path before the daemon's words of why, which name none (C152); the only
/// halt is the ceiling met (C25).
pub(crate) fn rails_text(rails: &acquisition_protocol::status::RailsStatus, now: i64) -> String {
    let journal = match (&rails.journal_path, &rails.journal) {
        (Some(path), Some(words)) if words != path => format!("{path} {words}"),
        (_, Some(words)) => words.clone(),
        (_, None) => "off".to_string(),
    };
    let mut out = format!(
        "rails:  sends {}{} since this daemon started · journal {journal}\n",
        rails.sends,
        rails.max_sends.map_or(String::new(), |m| format!("/{m}")),
    );
    if rails.stopping {
        out.push_str(STOPPING);
        out.push('\n');
    }
    out.push_str(&closures_text(&rails.closures, now));
    if let Some(cause) = &rails.halted {
        // The ceiling is this lifetime's and never persisted (rails.rs):
        // the next daemon starts under a fresh one.
        out.push_str(&format!(
            "HALTED: {cause}\n        the ceiling is this daemon's alone: `acq daemon stop`, and the next one starts fresh\n"
        ));
    }
    out
}

/// C216 (the ladder): each closure in the shared words, then what to do,
/// which is to wait; at the hour's cap its waiting work no longer keeps the
/// daemon up (C217).
pub(crate) fn closures_text(
    closures: &[acquisition_protocol::status::Closure],
    now: i64,
) -> String {
    use acquisition_protocol::status::ClosureKind;
    let mut out = String::new();
    for closure in closures {
        out.push_str(&format!(
            "CLOSED: {}\n",
            acquisition_verbs::words::closure_words(closure, now)
        ));
        out.push_str(
            "        nothing to run: each wait is at most an hour, then one send goes as its trial, and no verb opens it sooner; work under it waits\n",
        );
        match closure.kind {
            ClosureKind::Block => out.push_str(
                "        the job Cloudflare answered failed for good: do not submit it again\n",
            ),
            ClosureKind::Run => out.push_str(
                "        once it reopens, list the league again: what was fetched just before may be older than GGG's state\n",
            ),
            ClosureKind::Limited => {}
        }
        // the ladder's cap (C216), the store's to say: the status carries
        // the length, not the cap
        if closure.secs >= acquisition_store::closures::CAP_SECS {
            out.push_str(
                "        at the hour's cap: one trial an hour, and work waiting under it no longer keeps the daemon up\n",
            );
            if closure.kind == ClosureKind::Run {
                out.push_str(
                    "        a route that keeps failing may mean GGG's API changed: check whether a newer acq exists\n",
                );
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// C216 (the ladder): a closure's trial is said from the status's
    /// facts at the answer's `now`: out, when it goes, or due with the
    /// next send; the hour's cap adds that its work no longer keeps the
    /// daemon up, and a run's at the cap what a route that keeps failing
    /// may mean. The words are the golden's
    /// (`daemon_stalled/a_status_with_closures`); this holds which are
    /// chosen when.
    #[test]
    fn c216_a_closures_trial_and_cap_are_said_from_its_facts() {
        use acquisition_protocol::status::{Closure, ClosureKind, RailsStatus};
        let rails = RailsStatus {
            closures: vec![Closure {
                kind: ClosureKind::Run,
                routes: vec!["stash@A#1".into()],
                since: 1_800_000_000,
                secs: 120,
                until: 1_800_000_120,
                trial_out: false,
            }],
            ..RailsStatus::default()
        };
        let text = rails_text(&rails, 1_800_000_080);
        assert!(
            text.contains("CLOSED: stash@A#1 — ") && text.contains("until ~40s from now"),
            "{text}"
        );
        let due = rails_text(&rails, 1_800_000_120);
        assert!(
            due.contains("ended: the next send on it is its trial"),
            "{due}"
        );
        let mut out = rails.clone();
        out.closures[0].trial_out = true;
        let out = rails_text(&out, 1_800_000_200);
        assert!(
            out.contains("its trial is out") && !out.contains("ended:"),
            "{out}"
        );
        assert!(!text.contains("cap"), "{text}");
        let mut capped = rails.clone();
        assert_eq!(
            acquisition_store::closures::CAP_SECS,
            3600,
            "the help, the refusals and the MCP say the cap as an hour: \
             `git grep -n 'an hour'`, and change those words with it"
        );
        capped.closures[0].secs = acquisition_store::closures::CAP_SECS;
        let at_cap = rails_text(&capped, 1_800_000_080);
        assert!(
            at_cap.contains("no longer keeps the daemon up")
                && at_cap.contains("GGG's API changed"),
            "{at_cap}"
        );
        capped.closures[0].kind = ClosureKind::Limited;
        let limited = rails_text(&capped, 1_800_000_080);
        assert!(
            limited.contains("no longer keeps the daemon up")
                && !limited.contains("GGG's API changed"),
            "{limited}"
        );
    }

    /// C133: a daemon that has begun to exit says so on a line of its
    /// own, before a halt it also holds; one that has not says nothing
    /// of it.
    #[test]
    fn c133_a_stopping_daemon_says_so_before_any_halt() {
        use acquisition_protocol::status::RailsStatus;
        let rails = RailsStatus {
            stopping: true,
            halted: Some("ceiling: 3 of 3 sends used this daemon lifetime".into()),
            ..RailsStatus::default()
        };
        let text = rails_text(&rails, 1_800_000_000);
        let stopping = text
            .find("\nSTOPPING: this daemon has begun to exit; it sends nothing new and refuses new work until it is gone, and then a job command that may start a daemon starts a new one\n")
            .unwrap_or_else(|| panic!("no stopping line: {text}"));
        let halted = text
            .find("\nHALTED: ")
            .unwrap_or_else(|| panic!("no halt: {text}"));
        assert!(stopping < halted, "{text}");
        let running = rails_text(
            &RailsStatus {
                stopping: false,
                ..rails
            },
            1_800_000_000,
        );
        assert!(!running.contains("STOPPING"), "{running}");
    }

    /// C146 (a count says what it counts): the sends and the policies
    /// learned are this daemon's lifetime's, never persisted, said beside
    /// a journal path that spans lifetimes (unsaid, `sends 17` reads as the
    /// day's count).
    #[test]
    fn c146_daemon_status_says_its_counts_are_this_daemons_lifetimes() {
        let text = running_text("ok");
        assert!(
            text.contains("  policies learned: 3 since this daemon started\n"),
            "{text}"
        );
        assert!(
            text.contains(
                "rails:  sends 17 since this daemon started · journal /j/journal.jsonl\n"
            ),
            "{text}"
        );
    }

    /// A keyring still being read is what `auth status` says of it, never
    /// the warning of a token held in memory alone, which any other word
    /// but `ok` keeps.
    #[test]
    fn daemon_status_says_a_restore_as_auth_status_does_and_warns_of_no_token() {
        let restoring = running_text("restoring");
        let said = format!("keyring: {}\n", crate::auth_cmd::RESTORING);
        assert!(restoring.contains(&said), "{restoring}");
        assert!(!restoring.contains("memory-only"), "{restoring}");
        let unavailable = running_text("unavailable: no keychain");
        assert!(
            unavailable.contains(
                "KEYRING: unavailable: no keychain — a rotated refresh token may be memory-only\n"
            ),
            "{unavailable}"
        );
        assert!(!running_text("ok").to_lowercase().contains("keyring"));
    }

    /// `daemon status`'s text for a daemon of this build that has run a
    /// minute, its keyring word `keyring`.
    fn running_text(keyring: &str) -> String {
        use acquisition_client::client::{DaemonId, Reported};
        use acquisition_protocol::status::RailsStatus;
        let rails = RailsStatus {
            halted: None,
            stopping: false,
            refresh_failed: None,
            sends: 17,
            max_sends: None,
            journal: Some("/j/journal.jsonl".into()),
            journal_path: Some("/j/journal.jsonl".into()),
            closures: vec![],
        };
        let status = Response::DaemonStatus {
            pid: 4242,
            version: "0.0.1".into(),
            contract: "ffffffffffff".into(),
            provider: "mock".into(),
            uptime_seconds: 61,
            idle_shutdown_seconds: 3600,
            connections: 1,
            jobs_waiting: 0,
            jobs_running: 0,
            policies_known: 3,
            in_flight: 0,
            rails,
            keyring: keyring.into(),
            log: None,
        };
        let identity = DaemonId::judged(
            Reported {
                pid: 4242,
                version: "0.0.1".into(),
                contract: "ffffffffffff".into(),
                artifact: None,
                provider: "mock".into(),
                world: "/w".into(),
            },
            "/run/acq/w.sock".into(),
            Ok("/w".into()),
        );
        daemon_text(&DaemonReport::Running {
            status: Box::new(status),
            identity: Box::new(identity),
        })
    }
}
