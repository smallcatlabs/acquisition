//! PROTOTYPE for `roadmap/briefs/hindsight-4-design.md`, doubt 3 (the
//! hand-over under kills). One process that wants `n` GETs on one or more
//! routes, sending with no daemon: an OS file lock taken for each send, and
//! the limiter's state passed to the next sender in a hand-over file.
//!
//! The principle under test: a sender's knowledge of the server is inherited
//! whole from a clean hand-over, or learned again by a HEAD probe a route;
//! never rebuilt from records.
//!
//! A hold: take `ggg.lock`; read the pid the lock file holds; read
//! `handover`; decide whether the lifetime goes on; read the block mark
//! (`block`, standing in for the daemon's `rails.json`) and the login mark
//! (`login-required`) and refuse if either is set; then, before each send of
//! the hold, write `handover` with the word `held` (the state as it stood
//! before that send), and before the hold's first send write our pid into the
//! lock file; send; fold the answer's headers; write the state and the word
//! `handed over`; release. A hold that sends nothing writes nothing, so the
//! lock file and the hand-over still name the last sender. Waiting for a
//! window happens with the lock released. Only a SIGKILL leaves `held`;
//! SIGINT and SIGTERM drain.
//!
//! Tokens (`--tokens <margin>`): `token` stands in for the keyring's item
//! (both tokens and the access token's expiry). It is read once before the
//! first hold. Before a send that carries the access token, under the lock: if
//! our copy is within `margin` seconds of expiry, read the item again; refresh
//! only if that copy is still near expiry; save the new item before the lock
//! is released. An `invalid_grant` writes `login-required`.
//!
//! A block answer (403 with `cf-mitigated`) to any request writes `block`
//! before the hold hands over, and the process stops.
//!
//! Usage: handover <world-dir> <host:port> <div> <who> <route>[,<route>...] <n>
//!          [--tokens <margin-secs>] [--control <defect>]...
//! GET i goes to the i-th route of the list, cycling. The controls are
//! deliberate defects for the trial's control arms: trust-held, no-lock,
//! no-pad, no-mark-check, no-reread, shared-state, pid-at-take.
//! Every event is one line appended to `<world-dir>/events.log`.
//!
//! TRIAL-ONLY hook: `HANDOVER_TRIAL_PAUSE=<point>:<secs>[,<point>:<secs>]`.
//! At a named point the sender claims `<world-dir>/trial-arm.<point>` by
//! renaming it; if the claim succeeds it logs `pause point=<point>`, sleeps,
//! and logs `pause-end`. Without the variable no file is looked at. Points:
//! `after-lock` (the lock just taken, nothing read or written), `before-held`
//! (the hold's first send decided, nothing of it written), `block-unmarked`
//! (a block answer received, the mark not written), `token-unsaved` (a
//! refresh granted, the item not saved).
//!
//! Exit status: 0 done or interrupted, 3 refused or stopped by a block, 4
//! refused or stopped for want of a login.

use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::time::Duration;

/// Seconds on CLOCK_BOOTTIME: shared by every process on this boot, counts
/// through a suspend, restarts at a boot (which is why the boot id is beside it).
fn boot_now() -> f64 {
    let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut ts) };
    ts.tv_sec as f64 + ts.tv_nsec as f64 * 1e-9
}

fn boot_id() -> String {
    std::fs::read_to_string("/proc/sys/kernel/random/boot_id").expect("boot id").trim().to_string()
}

// An interrupt is no death: the handler only marks it (and when, by a clock
// that is async-signal-safe to read); the send in flight finishes.
static STOP: AtomicBool = AtomicBool::new(false);
static STOP_AT: AtomicU64 = AtomicU64::new(0);
extern "C" fn on_signal(_: libc::c_int) {
    if !STOP.swap(true, SeqCst) {
        STOP_AT.store(boot_now().to_bits(), SeqCst);
    }
}
fn catch_interrupts() {
    unsafe {
        let mut sa: libc::sigaction = std::mem::zeroed();
        sa.sa_sigaction = on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t;
        sa.sa_flags = libc::SA_RESTART; // a read in flight goes on; the send completes
        libc::sigemptyset(&mut sa.sa_mask);
        libc::sigaction(libc::SIGINT, &sa, std::ptr::null_mut());
        libc::sigaction(libc::SIGTERM, &sa, std::ptr::null_mut());
    }
}

#[derive(Default)]
struct Controls {
    trust_held: bool,    // DEFECT: continue a lifetime whose last holder left `held`
    no_lock: bool,       // DEFECT: never take the lock
    no_pad: bool,        // DEFECT: no bucket padding
    no_mark_check: bool, // DEFECT: never read the block mark
    no_reread: bool,     // DEFECT: refresh with the item read at start, never read again
    shared_state: bool,  // DEFECT: one limiter state for every route
    pid_at_take: bool,   // the first prototype's order: our pid into the lock file as the lock is taken
}

/// What the limiter knows of one route: GGG's rules as the headers state
/// them, a restriction's end, and the hits of this lifetime (boot seconds).
#[derive(Clone, Default)]
struct RouteState {
    rules: String,
    hold_until: f64,
    hits: Vec<f64>,
}
type State = BTreeMap<String, RouteState>;

struct HandOver {
    held: bool,
    boot: String,
    pid: u32,
    life: String,
    state: State,
}

struct Rule {
    max: usize,
    period: f64,
    pad: f64,
}

/// The keyring's item, as this process last read or wrote it.
#[derive(Clone)]
struct Item {
    access: String,
    refresh: String,
    expires: f64, // boot seconds
}

/// One hold: the lock, the lifetime and state it runs in, and whether it has
/// sent anything (and so must hand over).
struct Hold {
    lock: File,
    life: String,
    state: State,
    sent: bool,
}

enum Outcome {
    Done,
    Stopped,
    Refused(&'static str), // "blocked" or "login-required"
}

struct Sender {
    dir: PathBuf,
    origin: String,
    div: f64,
    who: String,
    routes: Vec<String>,
    ctl: Controls,
    boot: String,
    pid: u32,
    log: File,
    last_get: Option<(usize, f64, f64)>, // (i, sent, done)
    margin: Option<f64>,                 // tokens on: refresh when this near expiry
    item: Option<Item>,
    rejected_access: Option<String>, // an access token a 401 refused
    pauses: Vec<(String, f64)>,
}

impl Sender {
    fn log(&mut self, event: &str) {
        let line = format!("{:.6} {} {} {event}\n", boot_now(), self.pid, self.who);
        let _ = self.log.write_all(line.as_bytes()); // O_APPEND, one write a line
    }

    /// TRIAL-ONLY: pause at `point` if the trial armed it and we claim the arm.
    fn pause(&mut self, point: &str) {
        let Some(secs) = self.pauses.iter().find(|p| p.0 == point).map(|p| p.1) else { return };
        let arm = self.dir.join(format!("trial-arm.{point}"));
        if std::fs::rename(&arm, self.dir.join(format!("trial-arm.{point}.{}", self.pid))).is_ok() {
            self.log(&format!("pause point={point} secs={secs}"));
            std::thread::sleep(Duration::from_secs_f64(secs));
            self.log(&format!("pause-end point={point}"));
        }
    }

    /// The state's key for a route: the route, or one for all (the defect).
    fn key(&self, route: &str) -> String {
        if self.ctl.shared_state { "shared".into() } else { route.into() }
    }

    /// Rules by position, as the daemon classifies them: the first window's
    /// hidden bucket is 5 s, every later one's 60 s (N12); the pad is the
    /// whole bucket (N13).
    fn rules(&self, text: &str) -> Vec<Rule> {
        text.split(',')
            .enumerate()
            .filter_map(|(i, t)| {
                let mut p = t.split(':');
                let (max, period) = (p.next()?.parse().ok()?, p.next()?.parse::<f64>().ok()?);
                let pad = if self.ctl.no_pad { 0.0 } else { (if i == 0 { 5.0 } else { 60.0 }) / self.div };
                Some(Rule { max, period: period / self.div, pad })
            })
            .collect()
    }

    fn write_pid(&self, f: &mut File) {
        f.set_len(0).expect("truncate lock");
        f.seek(SeekFrom::Start(0)).expect("seek lock");
        writeln!(f, "{}", self.pid).expect("write pid");
    }

    /// The lock, polled, never waited on forever; then the pid found in its
    /// file. Ours is written over it before the hold's first send (or here,
    /// under `pid-at-take`, as the first prototype did).
    fn take_lock(&mut self) -> (File, Option<u32>) {
        let mut f = OpenOptions::new().read(true).write(true).create(true).truncate(false)
            .open(self.dir.join("ggg.lock")).expect("open lock");
        if !self.ctl.no_lock {
            let deadline = boot_now() + 120.0;
            loop {
                match f.try_lock() {
                    Ok(()) => break,
                    Err(std::fs::TryLockError::WouldBlock) if boot_now() < deadline => {
                        std::thread::sleep(Duration::from_millis(1))
                    }
                    Err(e) => panic!("lock not taken: {e:?}"),
                }
            }
        }
        self.pause("after-lock");
        let mut text = String::new();
        let _ = f.read_to_string(&mut text);
        let found = text.trim().parse().ok();
        if self.ctl.pid_at_take {
            self.write_pid(&mut f);
        }
        (f, found)
    }

    fn read_handover(&self) -> Result<Option<HandOver>, &'static str> {
        let text = match std::fs::read_to_string(self.dir.join("handover")) {
            Ok(t) => t,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err("unreadable"),
        };
        let mut lines = text.lines();
        if lines.next() != Some("handover v2") {
            return Err("unknown-form");
        }
        let mut field = |k: &str| lines.next().and_then(|l| l.strip_prefix(k)).and_then(|l| l.strip_prefix(' ')).map(str::to_string);
        let held = match field("word").as_deref() {
            Some("held") => true,
            Some("handed over") => false,
            _ => return Err("unparsable"),
        };
        let boot = field("boot").ok_or("unparsable")?;
        let _time: f64 = field("time").and_then(|t| t.parse().ok()).ok_or("unparsable")?;
        let pid = field("pid").and_then(|t| t.parse().ok()).ok_or("unparsable")?;
        let life = field("life").ok_or("unparsable")?;
        let mut state = State::new();
        for l in lines {
            let mut it = l.split(' ');
            let (Some("route"), Some(route), Some(rules), Some(hold)) = (it.next(), it.next(), it.next(), it.next()) else {
                return Err("unparsable");
            };
            let hold_until = hold.parse().map_err(|_| "unparsable")?;
            let hits = it.map(|h| h.parse::<f64>()).collect::<Result<_, _>>().map_err(|_| "unparsable")?;
            state.insert(route.into(), RouteState { rules: rules.into(), hold_until, hits });
        }
        Ok(Some(HandOver { held, boot, pid, life, state }))
    }

    /// Replaced whole (write, then rename). Not synced: a loss of power is a
    /// boot, and a boot is a new lifetime.
    fn write_handover(&self, held: bool, life: &str, state: &State) {
        let mut s = format!(
            "handover v2\nword {}\nboot {}\ntime {:.6}\npid {}\nlife {life}\n",
            if held { "held" } else { "handed over" }, self.boot, boot_now(), self.pid
        );
        for (route, r) in state {
            s += &format!("route {route} {} {:.6}", r.rules, r.hold_until);
            for h in &r.hits {
                s += &format!(" {h:.6}");
            }
            s += "\n";
        }
        self.replace("handover", &s);
    }

    /// A small file replaced whole: written beside, then renamed over.
    fn replace(&self, name: &str, text: &str) {
        let tmp = self.dir.join(format!("{name}.{}.tmp", self.pid));
        std::fs::write(&tmp, text).expect("write beside");
        std::fs::rename(&tmp, self.dir.join(name)).expect("rename over");
    }

    /// The lifetime goes on only from a clean hand-over of this boot whose
    /// writer is the pid the lock's file named. Otherwise: why not.
    fn decide(&self, lock_pid: Option<u32>) -> Result<(String, State), String> {
        let ho = match self.read_handover() {
            Ok(Some(ho)) => ho,
            Ok(None) => return Err("no-handover".into()),
            Err(why) => return Err(why.into()),
        };
        if ho.boot != self.boot {
            return Err("other-boot".into());
        }
        if ho.held && !self.ctl.trust_held {
            return Err(format!("held handover-pid={}", ho.pid));
        }
        if lock_pid != Some(ho.pid) {
            return Err(format!("pid-mismatch lock-pid={} handover-pid={}", lock_pid.map_or("none".into(), |p| p.to_string()), ho.pid));
        }
        Ok((ho.life, ho.state))
    }

    /// Before each send of a hold: `held`, with the state as it stands; and
    /// before the first, our pid into the lock file (after `held`, so a kill
    /// before `held` leaves the lock file and the hand-over naming the same
    /// last sender).
    fn begin_send(&mut self, h: &mut Hold) {
        if !h.sent {
            self.pause("before-held");
        }
        self.write_handover(true, &h.life, &h.state);
        if !h.sent && !self.ctl.pid_at_take {
            self.write_pid(&mut h.lock);
        }
        h.sent = true;
    }

    /// Hand over: the state and `handed over`, if the hold sent anything
    /// (under `pid-at-take`, always, as the first prototype did, since the
    /// lock file already names us).
    fn end_hold(&self, h: Hold) {
        if h.sent || self.ctl.pid_at_take {
            self.write_handover(false, &h.life, &h.state);
        }
        drop(h.lock);
    }

    /// A block answer: the mark before the hand-over, then stop.
    fn on_block(&mut self, h: Hold, during: &str) -> Outcome {
        self.log(&format!("block-answer during={during}"));
        self.pause("block-unmarked");
        self.replace("block", &format!("blocked by-pid={} at={:.6}\n", self.pid, boot_now()));
        self.log("block-marked");
        self.end_hold(h);
        Outcome::Refused("blocked")
    }

    fn bearer(&self) -> Option<String> {
        self.item.as_ref().map(|i| format!("Bearer {}", i.access))
    }

    fn read_item(&self) -> Option<Item> {
        let text = std::fs::read_to_string(self.dir.join("token")).ok()?;
        let mut it = text.lines();
        if it.next()? != "item v1" {
            return None;
        }
        let mut f = |k: &str| it.next().and_then(|l| l.strip_prefix(k)).and_then(|l| l.strip_prefix(' ')).map(str::to_string);
        let (access, refresh, boot) = (f("access")?, f("refresh")?, f("boot")?);
        let expires: f64 = f("expires")?.parse().ok()?;
        // an expiry from another boot is no expiry: refresh
        Some(Item { access, refresh, expires: if boot == self.boot { expires } else { 0.0 } })
    }

    /// Under the lock, before a send that carries the access token.
    fn ensure_token(&mut self, h: &mut Hold) -> Result<(), Outcome> {
        let Some(margin) = self.margin else { return Ok(()) };
        let mine = self.item.clone().expect("item read at start");
        let near = |i: &Item, me: &Sender| i.expires - boot_now() <= margin || me.rejected_access.as_deref() == Some(&i.access);
        if !near(&mine, self) {
            return Ok(());
        }
        if !self.ctl.no_reread {
            let disk = self.read_item().expect("token item unreadable");
            let fresh = !near(&disk, self);
            self.log(&format!("token-reread mine={} disk={} fresh={fresh}", mine.refresh, disk.refresh));
            self.item = Some(disk);
            if fresh {
                return Ok(());
            }
        }
        let presented = self.item.as_ref().unwrap().refresh.clone();
        self.begin_send(h);
        self.log(&format!("refresh-sent presented={presented}"));
        let sent = boot_now();
        let body = format!("grant_type=refresh_token&refresh_token={presented}");
        let path = format!("/oauth/token/{}/{}", self.who, self.pid);
        match http(&self.origin, "POST", &path, None, Some(&body)) {
            Ok((403, hd, _)) if hd.contains_key("cf-mitigated") => {
                let h = std::mem::replace(h, dummy_hold());
                Err(self.on_block(h, "refresh"))
            }
            Ok((200, _, b)) => {
                let (Some(access), Some(refresh), Some(ttl)) =
                    (json_str(&b, "access_token"), json_str(&b, "refresh_token"), json_num(&b, "expires_in"))
                else {
                    panic!("token answer unparsable: {b}")
                };
                self.log(&format!("refresh-done status=200 got={refresh}"));
                self.pause("token-unsaved");
                // the expiry counts from when the refresh left, never from its answer
                let item = Item { access, refresh, expires: sent + ttl };
                self.replace("token", &format!("item v1\naccess {}\nrefresh {}\nboot {}\nexpires {:.6}\n",
                    item.access, item.refresh, self.boot, item.expires));
                self.log(&format!("refresh-saved refresh={}", item.refresh));
                self.item = Some(item);
                self.rejected_access = None;
                Ok(())
            }
            Ok((400, _, b)) if b.contains("invalid_grant") => {
                self.log(&format!("refresh-done status=400 error=invalid_grant presented={presented}"));
                self.replace("login-required", &format!("by-pid={} presented={presented}\n", self.pid));
                self.log("login-required");
                let h = std::mem::replace(h, dummy_hold());
                self.end_hold(h);
                Err(Outcome::Refused("login-required"))
            }
            Ok((status, _, _)) => panic!("token endpoint answered {status}"),
            Err(e) => panic!("token endpoint lost: {e}"),
        }
    }

    /// Headers are the truth: rules replaced, a restriction held, and hits
    /// the server counts that this lifetime never saw added as of `now`.
    /// The local count is taken as of `sent`, the instant the request left
    /// (and a margin of 1/div), since the server counted as of its arrival:
    /// counting as of the answer made the short rule's fold add phantom hits
    /// for the wire's latency, which then counted in the long rule too.
    fn fold(&self, state: &mut State, key: &str, h: &Headers, sent: f64, now: f64) {
        let (Some(rules), Some(st)) = (h.get("x-rate-limit-account"), h.get("x-rate-limit-account-state")) else { return };
        let parsed = self.rules(rules);
        let r = state.entry(key.to_string()).or_default();
        r.rules = rules.clone();
        for (rule, s) in parsed.iter().zip(st.split(',')) {
            let server: usize = s.split(':').next().and_then(|x| x.parse().ok()).unwrap_or(0);
            let local = r.hits.iter().filter(|&&t| t > sent - rule.period - rule.pad - 1.0 / self.div).count();
            for _ in local..server {
                r.hits.push(now);
            }
            let restricted: f64 = s.split(':').nth(2).and_then(|x| x.parse().ok()).unwrap_or(0.0);
            if restricted > 0.0 {
                r.hold_until = r.hold_until.max(now + restricted / self.div + rule.pad);
            }
        }
        let keep = parsed.iter().map(|r| r.period + r.pad).fold(0.0, f64::max);
        r.hits.retain(|&t| t > now - keep);
        r.hits.sort_by(f64::total_cmp);
    }

    /// Seconds until the route admits one more send.
    fn wait(&self, r: &RouteState, now: f64) -> f64 {
        let mut until = r.hold_until;
        for rule in self.rules(&r.rules) {
            let span = rule.period + rule.pad;
            let inside: Vec<f64> = r.hits.iter().copied().filter(|&t| t > now - span).collect();
            if inside.len() >= rule.max {
                until = until.max(inside[inside.len() - rule.max] + span + 1.0 / self.div);
            }
        }
        (until - now).max(0.0)
    }

    /// One GET, in as many holds as the windows ask.
    fn get(&mut self, i: usize) -> Outcome {
        let route = self.routes[i % self.routes.len()].clone();
        let key = self.key(&route);
        loop {
            if STOP.load(SeqCst) {
                return Outcome::Stopped;
            }
            let (lock, lock_pid) = self.take_lock();
            let (life, state) = match self.decide(lock_pid) {
                Ok(x) => x,
                Err(why) => {
                    let life = format!("{}-{:.6}", self.pid, boot_now());
                    self.log(&format!("lifetime-new reason={why} life={life}"));
                    (life, State::new())
                }
            };
            if !self.ctl.no_mark_check && self.dir.join("block").exists() {
                self.log("refused reason=blocked");
                return Outcome::Refused("blocked");
            }
            if self.dir.join("login-required").exists() {
                self.log("refused reason=login-required");
                return Outcome::Refused("login-required");
            }
            let mut h = Hold { lock, life, state, sent: false };
            if !h.state.contains_key(&key) {
                // a lifetime owes a probe on each route before its first GET there
                if let Err(o) = self.ensure_token(&mut h) {
                    return o;
                }
                self.begin_send(&mut h);
                let sent = boot_now();
                let path = format!("/{route}/{}/{}/probe", self.who, self.pid);
                let (status, hd, _) = http(&self.origin, "HEAD", &path, self.bearer().as_deref(), None).expect("probe");
                if status == 403 && hd.contains_key("cf-mitigated") {
                    return self.on_block(h, "probe");
                }
                if status == 401 {
                    self.rejected_access = self.item.as_ref().map(|i| i.access.clone());
                }
                self.fold(&mut h.state, &key, &hd, sent, boot_now());
                let seen = hd.get("x-rate-limit-account-state").cloned().unwrap_or_default();
                self.log(&format!("probe status={status} route={route} life={} state={seen}", h.life));
            }
            let now = boot_now();
            let w = h.state.get(&key).map_or(0.0, |r| self.wait(r, now));
            if w > 0.0 || !h.state.contains_key(&key) || STOP.load(SeqCst) {
                self.end_hold(h);
                if !STOP.load(SeqCst) {
                    // a window to wait for, or a probe that taught nothing
                    std::thread::sleep(Duration::from_secs_f64(if w > 0.0 { w.min(1.0 / self.div) } else { 1.0 / self.div }));
                }
                continue;
            }
            if let Err(o) = self.ensure_token(&mut h) {
                return o;
            }
            self.begin_send(&mut h); // the state as it stood before this send
            let now = boot_now();
            h.state.get_mut(&key).unwrap().hits.push(now); // counted before it leaves
            self.log(&format!("get-sent i={i} route={route} life={}", h.life));
            let sent = boot_now();
            let path = format!("/{route}/{}/{}/{i}", self.who, self.pid);
            match http(&self.origin, "GET", &path, self.bearer().as_deref(), None) {
                Ok((403, hd, _)) if hd.contains_key("cf-mitigated") => {
                    self.log(&format!("get-done i={i} status=403 route={route}"));
                    return self.on_block(h, "get");
                }
                Ok((status, hd, _)) => {
                    let now = boot_now();
                    self.fold(&mut h.state, &key, &hd, sent, now);
                    if status == 429 {
                        let after: f64 = hd.get("retry-after").and_then(|x| x.parse().ok()).unwrap_or(60.0);
                        let r = h.state.get_mut(&key).unwrap();
                        r.hold_until = r.hold_until.max(now + (after + 60.0 + 1.0) / self.div);
                    }
                    if status == 401 {
                        self.rejected_access = self.item.as_ref().map(|i| i.access.clone());
                    }
                    let seen = hd.get("x-rate-limit-account-state").cloned().unwrap_or_default();
                    self.log(&format!("get-done i={i} status={status} route={route} state={seen}"));
                }
                Err(e) => {
                    // lost in transport: the hit stays counted
                    self.log(&format!("get-done i={i} status=0 route={route} wire={}", e.replace(' ', "_")));
                }
            };
            self.last_get = Some((i, sent, boot_now()));
            self.end_hold(h);
            return Outcome::Done;
        }
    }
}

/// What a hold is swapped for once it has been handed to `on_block` or ended.
fn dummy_hold() -> Hold {
    Hold { lock: File::open("/dev/null").expect("/dev/null"), life: String::new(), state: State::new(), sent: false }
}

fn json_str(body: &str, key: &str) -> Option<String> {
    let at = body.find(&format!("\"{key}\""))? + key.len() + 2;
    let rest = body[at..].trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    Some(rest[..rest.find('"')?].to_string())
}

fn json_num(body: &str, key: &str) -> Option<f64> {
    let at = body.find(&format!("\"{key}\""))? + key.len() + 2;
    let rest = body[at..].trim_start().strip_prefix(':')?.trim_start();
    let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e')).unwrap_or(rest.len());
    rest[..end].parse().ok()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 7 {
        eprintln!("usage: handover <world-dir> <host:port> <div> <who> <route>[,<route>...] <n> [--tokens <margin>] [--control <defect>]...");
        std::process::exit(2);
    }
    let mut ctl = Controls::default();
    let mut margin = None;
    let mut rest = a[7..].iter();
    while let Some(flag) = rest.next() {
        match (flag.as_str(), rest.next().map(String::as_str)) {
            ("--tokens", Some(m)) => margin = Some(m.parse::<f64>().expect("margin")),
            ("--control", Some("trust-held")) => ctl.trust_held = true,
            ("--control", Some("no-lock")) => ctl.no_lock = true,
            ("--control", Some("no-pad")) => ctl.no_pad = true,
            ("--control", Some("no-mark-check")) => ctl.no_mark_check = true,
            ("--control", Some("no-reread")) => ctl.no_reread = true,
            ("--control", Some("shared-state")) => ctl.shared_state = true,
            ("--control", Some("pid-at-take")) => ctl.pid_at_take = true,
            (f, v) => panic!("unknown flag {f} {v:?}"),
        }
    }
    let pauses: Vec<(String, f64)> = std::env::var("HANDOVER_TRIAL_PAUSE").ok().map_or(vec![], |v| {
        v.split(',').filter(|p| !p.is_empty()).map(|p| {
            let (point, secs) = p.split_once(':').expect("HANDOVER_TRIAL_PAUSE: <point>:<secs>,...");
            (point.to_string(), secs.parse().expect("pause secs"))
        }).collect()
    });
    catch_interrupts();
    let dir = PathBuf::from(&a[1]);
    std::fs::create_dir_all(&dir).expect("world dir");
    let log = OpenOptions::new().create(true).append(true).open(dir.join("events.log")).expect("log");
    let n: usize = a[6].parse().expect("n");
    let mut s = Sender {
        dir, origin: a[2].clone(), div: a[3].parse().expect("div"), who: a[4].clone(),
        routes: a[5].split(',').map(str::to_string).collect(), ctl,
        boot: boot_id(), pid: std::process::id(), log, last_get: None, margin, item: None, rejected_access: None, pauses,
    };
    if margin.is_some() {
        // once, before the first hold: a keychain prompt holds no lock
        s.item = Some(s.read_item().expect("token item unreadable"));
    }
    let c = &s.ctl;
    let controls: Vec<&str> = [(c.trust_held, "trust-held"), (c.no_lock, "no-lock"), (c.no_pad, "no-pad"),
        (c.no_mark_check, "no-mark-check"), (c.no_reread, "no-reread"), (c.shared_state, "shared-state"), (c.pid_at_take, "pid-at-take")]
        .iter().filter(|c| c.0).map(|c| c.1).collect();
    let item = s.item.as_ref().map_or("none".into(), |i| i.refresh.clone());
    s.log(&format!("start n={n} routes={} tokens={item} controls={}", a[5], if controls.is_empty() { "none".into() } else { controls.join(",") }));
    let mut done = 0;
    let mut refused = None;
    for i in 0..n {
        match s.get(i) {
            Outcome::Done => done += 1,
            Outcome::Stopped => break,
            Outcome::Refused(why) => {
                refused = Some(why);
                break;
            }
        }
        if STOP.load(SeqCst) {
            break;
        }
    }
    if let Some(why) = refused {
        s.log(&format!("exit how={why} gets={done}"));
        std::process::exit(if why == "blocked" { 3 } else { 4 });
    }
    if STOP.load(SeqCst) {
        let at = f64::from_bits(STOP_AT.load(SeqCst));
        let drained = match s.last_get {
            Some((i, sent, end)) if sent <= at && at <= end => i.to_string(),
            _ => "none".into(),
        };
        s.log(&format!("interrupt at={at:.6} drained={drained}"));
        s.log(&format!("exit how=interrupted gets={done}"));
    } else {
        s.log(&format!("exit how=normal gets={done}"));
    }
}

type Headers = std::collections::HashMap<String, String>;
fn http(origin: &str, method: &str, path: &str, auth: Option<&str>, body: Option<&str>) -> Result<(u16, Headers, String), String> {
    let mut s = TcpStream::connect(origin).map_err(|e| e.to_string())?;
    s.set_read_timeout(Some(Duration::from_secs(10))).ok();
    let mut req = format!("{method} {path} HTTP/1.1\r\nHost: {origin}\r\nUser-Agent: handover-prototype\r\nConnection: close\r\n");
    if let Some(a) = auth {
        req += &format!("Authorization: {a}\r\n");
    }
    if let Some(b) = body {
        req += &format!("Content-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\n", b.len());
    }
    req += "\r\n";
    req += body.unwrap_or("");
    s.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
    let mut buf = String::new();
    s.read_to_string(&mut buf).map_err(|e| e.to_string())?;
    let (head, rest) = buf.split_once("\r\n\r\n").unwrap_or((buf.as_str(), ""));
    let mut lines = head.split("\r\n");
    let status = lines.next().and_then(|l| l.split(' ').nth(1)).and_then(|x| x.parse().ok()).ok_or("no status")?;
    let headers = lines.filter_map(|l| l.split_once(": ").map(|(k, v)| (k.to_ascii_lowercase(), v.to_string()))).collect();
    Ok((status, headers, rest.to_string()))
}
