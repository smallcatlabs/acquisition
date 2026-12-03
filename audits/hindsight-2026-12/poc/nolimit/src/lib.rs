//! PROOF OF CONCEPT: the single rate-limit choke point as a LIBRARY shared by
//! independent processes, with no daemon and no IPC. Every process that links
//! this sends through `World::send`, and the only way to the wire is while
//! holding the world's send lock, an OS file lock: the choke point is the
//! lock, and the OS releases it if its holder dies.
//!
//! What is held, and where:
//!   send.lock   an exclusive `flock` held from admission until the response's
//!               headers are folded in: one send in flight on the machine
//!               (stricter than the daemon's cap of two), policies serialised.
//!   state.db    SQLite: each policy's limits and last server state, the
//!               wall-and-boot-clock times of recent sends, a halt mark.
//!               Written BEFORE a send leaves, so a process killed mid-send
//!               leaves a hit the next process counts (the daemon's rule for
//!               a send lost in transport), and the history survives every
//!               process ending (the daemon's does not survive a restart).
//!   token.json  stands in for the OS keyring: read and rotated only under
//!               the send lock, so two processes can never both spend one
//!               rotating refresh token.
//!
//! Headers are the truth: each response replaces the limits and tops the
//! local history up to the server's own count.

use rusqlite::{Connection, params};
use std::fs::File;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Seconds on a clock every process on this boot shares and suspend cannot
/// stall (Linux CLOCK_BOOTTIME; macOS has mach_continuous_time, Windows
/// QueryInterruptTime). A per-process monotonic `Instant` cannot be shared.
pub fn boot_now() -> f64 {
    let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut ts) };
    ts.tv_sec as f64 + ts.tv_nsec as f64 * 1e-9
}

pub struct World { dir: PathBuf, db: Connection, origin: String, div: f64, agent: String }

#[derive(Debug)]
pub enum Refused { Halted(String), Server(u16), Wire(String) }

#[derive(Debug, Clone)]
struct Rule { max: u32, period: f64, pad: f64 }

pub struct Sent { pub status: u16, pub waited: f64, pub lock_overhead: f64 }

impl World {
    /// `div` scales every server-told time, for a test server that runs its
    /// windows fast; production is 1.
    pub fn open(dir: &Path, origin: &str, div: f64, agent: &str) -> World {
        std::fs::create_dir_all(dir).unwrap();
        // the first switch to WAL is a race no busy timeout covers (the store's
        // `ensure_wal` meets the same one): make the file under the send lock
        let setup = File::options().create(true).append(true).open(dir.join("send.lock")).unwrap();
        setup.lock().unwrap();
        let db = Connection::open(dir.join("state.db")).unwrap();
        db.busy_timeout(Duration::from_secs(30)).unwrap();
        db.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL;
            CREATE TABLE IF NOT EXISTS policy(route TEXT PRIMARY KEY, name TEXT, rules TEXT, hold_until REAL NOT NULL DEFAULT 0);
            CREATE TABLE IF NOT EXISTS hit(route TEXT NOT NULL, at REAL NOT NULL);
            CREATE INDEX IF NOT EXISTS hit_at ON hit(route, at);
            CREATE TABLE IF NOT EXISTS mark(k TEXT PRIMARY KEY, v TEXT);").unwrap();
        drop(setup);
        World { dir: dir.into(), db, origin: origin.into(), div, agent: agent.into() }
    }

    fn rules(&self, route: &str) -> Option<Vec<Rule>> {
        let text: Option<String> = self.db.query_row("SELECT rules FROM policy WHERE route = ?1", [route], |r| r.get(0)).ok()?;
        Some(parse_rules(&text?, self.div))
    }

    /// How long until `route` admits one more send; 0 when it does now.
    fn wait(&self, route: &str, rules: &[Rule], now: f64) -> f64 {
        let hold: f64 = self.db.query_row("SELECT hold_until FROM policy WHERE route = ?1", [route], |r| r.get(0)).unwrap_or(0.0);
        let mut until = hold;
        for r in rules {
            // the max-th newest hit still inside the padded window frees the next slot
            let span = r.period + r.pad;
            let at: Option<f64> = self.db.query_row(
                "SELECT at FROM hit WHERE route = ?1 AND at > ?2 ORDER BY at DESC LIMIT 1 OFFSET ?3",
                params![route, now - span, r.max - 1], |row| row.get(0)).ok();
            if let Some(at) = at { until = until.max(at + span + 1.0 / self.div); }
        }
        (until - now).max(0.0)
    }

    /// Fold a response's headers in: limits replaced, and the history topped
    /// up to the server's count where it saw hits this machine never made.
    fn learn(&self, route: &str, h: &Headers, now: f64) {
        let (Some(name), Some(rules), Some(state)) = (h.get("x-rate-limit-policy"), h.get("x-rate-limit-account"), h.get("x-rate-limit-account-state")) else { return };
        self.db.execute("INSERT INTO policy(route, name, rules) VALUES (?1,?2,?3)
            ON CONFLICT(route) DO UPDATE SET name = ?2, rules = ?3", params![route, name, rules]).unwrap();
        for (r, s) in parse_rules(rules, self.div).iter().zip(state.split(',')) {
            let server: i64 = s.split(':').next().and_then(|x| x.parse().ok()).unwrap_or(0);
            let local: i64 = self.db.query_row("SELECT COUNT(*) FROM hit WHERE route = ?1 AND at > ?2", params![route, now - r.period - r.pad], |row| row.get(0)).unwrap();
            for _ in local..server { self.db.execute("INSERT INTO hit VALUES (?1, ?2)", params![route, now]).unwrap(); }
            let restricted: f64 = s.split(':').nth(2).and_then(|x| x.parse().ok()).unwrap_or(0.0);
            if restricted > 0.0 { self.hold(route, now + restricted / self.div + r.pad); }
        }
        self.db.execute("DELETE FROM hit WHERE at < ?1", [now - 86400.0]).unwrap();
    }
    fn hold(&self, route: &str, until: f64) {
        self.db.execute("UPDATE policy SET hold_until = MAX(hold_until, ?2) WHERE route = ?1", params![route, until]).unwrap();
    }

    /// The one door to the wire.
    pub fn send(&self, route: &str, path: &str) -> Result<Sent, Refused> {
        let lock_path = self.dir.join("send.lock");
        let mut waited = 0.0;
        loop {
            let lock = File::options().create(true).append(true).open(&lock_path).unwrap();
            lock.lock().unwrap();                       // every sender on the machine queues here
            let t0 = boot_now();
            if let Ok(why) = self.db.query_row("SELECT v FROM mark WHERE k = 'halt'", [], |r| r.get::<_, String>(0)) {
                return Err(Refused::Halted(why));       // a block admits nothing until a person clears it
            }
            let now = boot_now();
            let rules = match self.rules(route) {
                Some(r) => r,
                None => {                               // first contact: one HEAD teaches the policy, uncounted
                    let (status, h) = http(&self.origin, "HEAD", path, &self.agent, None, None).map_err(Refused::Wire)?;
                    if status >= 400 { return Err(Refused::Server(status)); }
                    self.learn(route, &h, now);
                    self.rules(route).ok_or(Refused::Wire("probe taught no policy".into()))?
                }
            };
            let w = self.wait(route, &rules, now);
            if w > 0.0 {
                drop(lock);                             // never sleep holding the lock: other routes go meanwhile
                let nap = w.min(1.0 / self.div);          // one-second slices, as the daemon's admission loop takes
                std::thread::sleep(Duration::from_secs_f64(nap));
                waited += nap;
                continue;
            }
            let bearer = self.bearer()?;                // refreshed here, under the lock, if it ran out
            // counted before it leaves: a process killed after this line leaves the hit behind
            let now = boot_now();
            self.db.execute("INSERT INTO hit VALUES (?1, ?2)", params![route, now]).unwrap();
            let overhead = boot_now() - t0;
            let (status, h) = match http(&self.origin, "GET", path, &self.agent, Some(&bearer), None) {
                Ok(x) => x,
                Err(e) => return Err(Refused::Wire(e)), // the hit stays: lost in transport is counted
            };
            let now = boot_now();
            self.learn(route, &h, now);
            if status == 429 {
                if h.get("x-rate-limit-policy").is_none() {
                    // a 429 that is not GGG's: a block. Marked, and nothing is sent after it.
                    self.db.execute("INSERT OR REPLACE INTO mark VALUES ('halt', 'a 429 without GGG''s headers')", []).unwrap();
                    return Err(Refused::Halted("block".into()));
                }
                let after: f64 = h.get("retry-after").and_then(|x| x.parse().ok()).unwrap_or(60.0);
                self.hold(route, now + (after + 60.0 + 1.0) / self.div);
                return Err(Refused::Server(429));
            }
            return if status < 300 { Ok(Sent { status, waited, lock_overhead: overhead }) } else { Err(Refused::Server(status)) };
        }
    }

    /// The access token, refreshed with the rotating refresh token when it
    /// has run out. Only ever called holding the send lock.
    fn bearer(&self) -> Result<String, Refused> {
        let p = self.dir.join("token.json");
        let text = std::fs::read_to_string(&p).unwrap_or_else(|_| "a0 r0 0".into());
        let mut it = text.split_whitespace();
        let (access, refresh, until) = (it.next().unwrap().to_string(), it.next().unwrap().to_string(), it.next().unwrap().parse::<f64>().unwrap());
        if boot_now() < until { return Ok(access); }
        let (status, _h, body) = http_body(&self.origin, "POST", "/token", &self.agent, None, Some(&refresh)).map_err(Refused::Wire)?;
        if status != 200 { return Err(Refused::Server(status)); }
        let field = |k: &str| body.split(&format!("\"{k}\": ")).nth(1).map(|s| s.trim_start_matches('"').split(['"', ',', '}']).next().unwrap().to_string());
        let (a, r, ttl) = (field("access_token").unwrap(), field("refresh_token").unwrap(), field("expires_in").unwrap().parse::<f64>().unwrap());
        let tmp = self.dir.join(format!("token.{}.tmp", std::process::id()));
        std::fs::write(&tmp, format!("{a} {r} {}", boot_now() + ttl * 0.8)).unwrap();
        std::fs::rename(&tmp, &p).unwrap();
        Ok(a)
    }
}

fn parse_rules(text: &str, div: f64) -> Vec<Rule> {
    // classified by position, as the daemon does: the first window's hidden
    // bucket is 5 s, every later one's 60 s; the pad is the whole bucket
    text.split(',').enumerate().filter_map(|(i, t)| {
        let mut p = t.split(':');
        let (max, period) = (p.next()?.parse().ok()?, p.next()?.parse::<f64>().ok()?);
        let pad = if std::env::var_os("NOLIMIT_NO_PAD").is_some() { 0.0 } else { (if i == 0 { 5.0 } else { 60.0 }) / div };
        Some(Rule { max, period: period / div, pad })
    }).collect()
}

type Headers = std::collections::HashMap<String, String>;
fn http(origin: &str, method: &str, path: &str, agent: &str, bearer: Option<&str>, body: Option<&str>) -> Result<(u16, Headers), String> {
    http_body(origin, method, path, agent, bearer, body).map(|(s, h, _)| (s, h))
}
fn http_body(origin: &str, method: &str, path: &str, agent: &str, bearer: Option<&str>, body: Option<&str>) -> Result<(u16, Headers, String), String> {
    let mut s = TcpStream::connect(origin).map_err(|e| e.to_string())?;
    s.set_read_timeout(Some(Duration::from_secs(10))).ok();
    let mut req = format!("{method} {path} HTTP/1.1\r\nHost: {origin}\r\nUser-Agent: {agent}\r\nConnection: close\r\n");
    if let Some(b) = bearer { req += &format!("Authorization: Bearer {b}\r\n"); }
    if let Some(b) = body { req += &format!("Content-Length: {}\r\n", b.len()); }
    req += "\r\n";
    if let Some(b) = body { req += b; }
    s.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
    let mut buf = String::new();
    s.read_to_string(&mut buf).map_err(|e| e.to_string())?;
    let (head, body) = buf.split_once("\r\n\r\n").ok_or("short answer")?;
    let mut lines = head.split("\r\n");
    let status: u16 = lines.next().and_then(|l| l.split(' ').nth(1)).and_then(|x| x.parse().ok()).ok_or("no status")?;
    let headers = lines.filter_map(|l| l.split_once(": ").map(|(k, v)| (k.to_ascii_lowercase(), v.to_string()))).collect();
    Ok((status, headers, body.to_string()))
}
