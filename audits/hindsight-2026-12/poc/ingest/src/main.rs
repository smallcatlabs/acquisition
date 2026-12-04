//! MEASUREMENT, not a product: how long `Store::record` takes for one
//! stash-tab response when the store already holds a large account, and
//! how long `Store::open` takes on that store. A design under study would
//! hold an OS file lock from before a send until its body is ingested;
//! this is the ingest's share of that hold.
//!
//! It never writes to a world it is given: each case runs on a fresh copy
//! of the world's `mock/` files under `--scratch`, and the copies are
//! removed at the end (unless `--keep`). The bodies come from the world's
//! own `responses.jsonl`, the file the world was written from
//! (`tools/ask-times.py`, through the store's `responses-world` example).
//!
//! Only the `record` call is timed (its commit included), and only the
//! `open` call for the open. The first record after an open is reported
//! on its own (cold per-connection page cache and statement cache), and
//! the statistics are over the repetitions after it.
//!
//! ```sh
//! ingest --scratch <dir> [--cache cold|warm] [--reps N] [--opens N] [--keep] <world-dir>...
//! ```

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use acquisition_store::{Endpoint, Ingest, Store};
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde_json::{Value, json};

const REALM: &str = "pc";
const LEAGUE: &str = "Standard";
/// A quad tab's grid is 24 by 24: the most items a regular tab holds.
const QUAD: usize = 576;
/// `--cache warm`: each copy read through once after it is made, so the
/// OS page cache holds it, as it holds a store in daily use.
static WARM: AtomicBool = AtomicBool::new(false);

struct Args {
    scratch: PathBuf,
    reps: usize,
    opens: usize,
    keep: bool,
    warm: bool,
    worlds: Vec<PathBuf>,
}

fn args() -> Result<Args> {
    const USAGE: &str = "usage: ingest --scratch <dir> [--cache cold|warm] [--reps N] [--opens N] [--keep] <world-dir>...";
    let mut a = Args {
        scratch: PathBuf::new(),
        reps: 30,
        opens: 20,
        keep: false,
        warm: false,
        worlds: Vec::new(),
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        let mut value = |name: &str| {
            it.next()
                .ok_or_else(|| anyhow!("{name} takes a value\n{USAGE}"))
        };
        match arg.as_str() {
            "--scratch" => a.scratch = PathBuf::from(value("--scratch")?),
            "--reps" => a.reps = value("--reps")?.parse()?,
            "--opens" => a.opens = value("--opens")?.parse()?,
            "--keep" => a.keep = true,
            "--cache" => match value("--cache")?.as_str() {
                "warm" => a.warm = true,
                "cold" => a.warm = false,
                other => bail!("--cache is warm or cold, not {other:?}\n{USAGE}"),
            },
            "-h" | "--help" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            f if f.starts_with("--") => bail!("unknown argument {f:?}\n{USAGE}"),
            w => a.worlds.push(PathBuf::from(w)),
        }
    }
    ensure!(
        !a.scratch.as_os_str().is_empty(),
        "--scratch is required\n{USAGE}"
    );
    ensure!(
        !a.worlds.is_empty(),
        "at least one world directory\n{USAGE}"
    );
    ensure!(
        a.reps >= 2 && a.opens >= 2,
        "--reps and --opens are at least 2"
    );
    Ok(a)
}

/// Copy every regular file of `<world>/mock` (the facts file and any
/// `-wal`/`-shm` beside it) into a fresh `dst`; the facts file's path.
fn fresh_copy(world: &Path, dst: &Path) -> Result<PathBuf> {
    if dst.exists() {
        std::fs::remove_dir_all(dst)?;
    }
    std::fs::create_dir_all(dst)?;
    let src = world.join("mock");
    let mut facts = None;
    for entry in std::fs::read_dir(&src).with_context(|| format!("reading {}", src.display()))? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let name = entry.file_name();
        let to = dst.join(&name);
        std::fs::copy(entry.path(), &to)?;
        // Made durable before anything is timed, as a store that has sat
        // on disk is: a copy's dirty pages are not the record's to flush.
        std::fs::File::open(&to)?.sync_all()?;
        if WARM.load(Ordering::Relaxed) {
            std::io::copy(&mut std::fs::File::open(&to)?, &mut std::io::sink())?;
        }
        let name = name.to_string_lossy();
        if name.ends_with(".db") && !name.ends_with(".annotations.db") {
            ensure!(facts.is_none(), "{} holds two facts files", src.display());
            facts = Some(to);
        }
    }
    std::fs::File::open(dst)?.sync_all()?;
    facts.ok_or_else(|| anyhow!("{} holds no facts file", src.display()))
}

/// What one durable write costs on the scratch directory's disk, apart
/// from SQLite: a fresh 4 KiB file written and `sync_data`'d, `n` times.
fn fsync_probe(scratch: &Path, n: usize) -> Result<Stats> {
    use std::io::Write;
    let path = scratch.join("fsync-probe");
    let mut times = Vec::with_capacity(n);
    for i in 0..n {
        let mut f = std::fs::File::create(&path)?;
        f.write_all(&[i as u8; 4096])?;
        let started = Instant::now();
        f.sync_data()?;
        times.push(started.elapsed().as_secs_f64() * 1e3);
        drop(f);
        std::fs::remove_file(&path)?;
    }
    Ok(stats(&times))
}

fn wal_len(facts: &Path) -> u64 {
    let mut p = facts.as_os_str().to_owned();
    p.push("-wal");
    std::fs::metadata(PathBuf::from(p))
        .map(|m| m.len())
        .unwrap_or(0)
}

fn endpoint(tab: &str) -> Endpoint {
    Endpoint::Stash {
        realm: REALM.into(),
        league: LEAGUE.into(),
        id: tab.into(),
        sub: None,
    }
}

/// One timed record; the elapsed milliseconds and what the store said.
fn record(store: &mut Store, tab: &str, body: &Value) -> Result<(f64, Ingest)> {
    let params = json!({ "realm": REALM, "league": LEAGUE });
    let at = acquisition_store::now();
    let ep = endpoint(tab);
    let started = Instant::now();
    let ingest = store.record(&ep, &params, 200, body, at)?;
    Ok((started.elapsed().as_secs_f64() * 1e3, ingest))
}

fn items_mut(body: &mut Value) -> &mut Vec<Value> {
    body["stash"]["items"]
        .as_array_mut()
        .expect("a stash body holds an items array")
}

fn tab_id(body: &Value) -> String {
    body["stash"]["id"]
        .as_str()
        .expect("a stash body has an id")
        .to_string()
}

struct Ids(u64);
impl Ids {
    /// A fresh 64-hex-digit item id, never one a world holds.
    fn item(&mut self) -> String {
        self.0 += 1;
        format!("bead{:060x}", self.0)
    }
    /// A fresh 10-hex-digit tab id.
    fn tab(&mut self) -> String {
        self.0 += 1;
        format!("be{:08x}", self.0)
    }
}

/// Every item (and any socketed item) of `body` under a fresh id.
fn reid(body: &mut Value, ids: &mut Ids) {
    for item in items_mut(body) {
        item["id"] = json!(ids.item());
        if let Some(socketed) = item.get_mut("socketedItems").and_then(Value::as_array_mut) {
            for s in socketed {
                if s.get("id").is_some() {
                    s["id"] = json!(ids.item());
                }
            }
        }
    }
}

/// Every integer in a mod line moved by `k`.
fn shift_numbers(text: &str, k: u64) -> String {
    let mut out = String::with_capacity(text.len() + 4);
    let mut digits = String::new();
    let flush = |digits: &mut String, out: &mut String| {
        if !digits.is_empty() {
            let n: u64 = digits.parse().unwrap_or(0);
            out.push_str(&(n + k).to_string());
            digits.clear();
        }
    };
    for c in text.chars() {
        if c.is_ascii_digit() {
            digits.push(c);
        } else {
            flush(&mut digits, &mut out);
            out.push(c);
        }
    }
    flush(&mut digits, &mut out);
    out
}

/// `base` with every item changed, distinctly for each `k`: the numbers
/// of its mod lines moved by `k`, or, for an item whose lines hold no
/// number (currency, a bare base), a note no world writes (`~b/o`).
fn jitter(base: &Value, k: u64) -> Value {
    let mut body = base.clone();
    for item in items_mut(&mut body) {
        let mut moved = false;
        if let Some(o) = item.as_object_mut() {
            for (key, value) in o.iter_mut() {
                if !key.ends_with("Mods") {
                    continue;
                }
                if let Some(lines) = value.as_array_mut() {
                    for line in lines {
                        if let Some(s) = line.as_str() {
                            let t = shift_numbers(s, k);
                            if t != s {
                                moved = true;
                                *line = json!(t);
                            }
                        }
                    }
                }
            }
        }
        if !moved {
            item["note"] = json!(format!("~b/o {k} exalted"));
        }
    }
    body
}

/// A full quad tab never seen: 576 items taken from the world's other
/// tabs (not `skip`), each under a fresh id and a slot of its own.
fn quad_tab(tabs: &[Value], skip: &str, ids: &mut Ids) -> Value {
    let id = ids.tab();
    let mut items = Vec::with_capacity(QUAD);
    'fill: for tab in tabs {
        if tab_id(tab) == skip {
            continue;
        }
        for item in tab["stash"]["items"].as_array().into_iter().flatten() {
            if items.len() == QUAD {
                break 'fill;
            }
            let slot = items.len();
            let mut item = item.clone();
            item["x"] = json!(slot % 24);
            item["y"] = json!(slot / 24);
            item["inventoryId"] = json!("StashQuad");
            items.push(item);
        }
    }
    let mut body = json!({ "stash": {
        "id": id, "name": "Quad bench", "type": "QuadStash", "index": tabs.len(),
        "metadata": { "colour": "7c5436", "items": items.len() }, "items": items,
    }});
    reid(&mut body, ids);
    body
}

/// A copy of `base` as a tab the store has never seen: fresh tab and
/// item ids.
fn as_new_tab(base: &Value, ids: &mut Ids) -> Value {
    let mut body = base.clone();
    body["stash"]["id"] = json!(ids.tab());
    reid(&mut body, ids);
    body
}

struct Stats {
    first: f64,
    median: f64,
    p95: f64,
    max: f64,
    n: usize,
}

fn stats(times: &[f64]) -> Stats {
    let mut rest = times[1..].to_vec();
    rest.sort_by(|a, b| a.partial_cmp(b).expect("no NaN"));
    let n = rest.len();
    let median = if n % 2 == 1 {
        rest[n / 2]
    } else {
        (rest[n / 2 - 1] + rest[n / 2]) / 2.0
    };
    let p95 = rest[((0.95 * n as f64).ceil() as usize).max(1) - 1];
    Stats {
        first: times[0],
        median,
        p95,
        max: rest[n - 1],
        n,
    }
}

#[derive(Clone, Copy)]
enum Case {
    Unchanged,
    Changed,
    FreshIds,
    NewTab,
}

impl Case {
    fn name(self) -> &'static str {
        match self {
            Case::Unchanged => "unchanged",
            Case::Changed => "every item changed",
            Case::FreshIds => "every item replaced",
            Case::NewTab => "new tab",
        }
    }
}

struct Row {
    case: Case,
    tab: &'static str,
    items: usize,
    stats: Stats,
    wal_frames_first: u64,
}

/// One case on a fresh copy: `reps + 1` timed records, each checked to
/// be what the case says it is.
fn run_case(
    world: &Path,
    copy: &Path,
    case: Case,
    which: &'static str,
    base: &Value,
    in_world: bool,
    reps: usize,
    ids: &mut Ids,
) -> Result<Row> {
    let facts = fresh_copy(world, copy)?;
    let n = base["stash"]["items"].as_array().map_or(0, Vec::len);
    let tab = tab_id(base);
    // A tab the world does not hold is landed first, then the store is
    // closed, so the timed records start from an open as cold as the
    // world's own tab's do.
    if !in_world && !matches!(case, Case::NewTab) {
        let mut store = Store::open(&facts)?;
        let (_, ing) = record(&mut store, &tab, base)?;
        ensure!(ing.added == n, "setup landed {} of {n}", ing.added);
    }
    let mut store = Store::open(&facts)?;
    let mut times = Vec::with_capacity(reps + 1);
    let mut wal_frames_first = 0;
    for r in 0..=reps {
        let (tab_r, body) = match case {
            Case::Unchanged => (tab.clone(), base.clone()),
            Case::Changed => (tab.clone(), jitter(base, r as u64 + 1)),
            Case::FreshIds => {
                let mut b = base.clone();
                reid(&mut b, ids);
                (tab.clone(), b)
            }
            Case::NewTab => {
                let b = as_new_tab(base, ids);
                (tab_id(&b), b)
            }
        };
        let wal_before = wal_len(&facts);
        let (ms, ing) = record(&mut store, &tab_r, &body)?;
        if r == 0 {
            // a WAL frame is a 24-byte header and one 4096-byte page
            wal_frames_first = wal_len(&facts).saturating_sub(wal_before.max(32)) / (4096 + 24);
        }
        let want = match case {
            Case::Unchanged => (0, 0, 0, 0),
            Case::Changed => (0, n, 0, 0),
            Case::FreshIds => (n, 0, 0, n),
            Case::NewTab => (n, 0, 0, 0),
        };
        let got = (ing.added, ing.changed, ing.moved, ing.removed);
        ensure!(
            ing.items == n && got == want && ing.withheld.is_none(),
            "{} / {which} rep {r}: (added, changed, moved, removed) {got:?} of {} items, \
             wanted {want:?} of {n}",
            case.name(),
            ing.items
        );
        times.push(ms);
    }
    drop(store);
    Ok(Row {
        case,
        tab: which,
        items: n,
        stats: stats(&times),
        wal_frames_first,
    })
}

/// A short-lived process's share, `reps` times on one copy: open, one
/// record, close (the last connection's close checkpoints the WAL into
/// the file and removes it). Each part timed apart; the world's own tab.
fn run_process_shaped(
    world: &Path,
    copy: &Path,
    case: Case,
    base: &Value,
    reps: usize,
) -> Result<[Stats; 4]> {
    let facts = fresh_copy(world, copy)?;
    let n = base["stash"]["items"].as_array().map_or(0, Vec::len);
    let tab = tab_id(base);
    let (mut open, mut rec, mut close, mut total) = (vec![], vec![], vec![], vec![]);
    for r in 0..=reps {
        let body = match case {
            Case::Unchanged => base.clone(),
            Case::Changed => jitter(base, r as u64 + 1),
            _ => bail!("process-shaped runs only unchanged and every item changed"),
        };
        let t0 = Instant::now();
        let mut store = Store::open(&facts)?;
        let t1 = Instant::now();
        let (_, ing) = record(&mut store, &tab, &body)?;
        let t2 = Instant::now();
        drop(store);
        let t3 = Instant::now();
        let want = if matches!(case, Case::Changed) { n } else { 0 };
        ensure!(
            ing.items == n && ing.changed == want && ing.added == 0 && ing.removed == 0,
            "process-shaped {} rep {r}: {} changed of {}",
            case.name(),
            ing.changed,
            ing.items
        );
        let ms = |a: Instant, b: Instant| (b - a).as_secs_f64() * 1e3;
        open.push(ms(t0, t1));
        rec.push(ms(t1, t2));
        close.push(ms(t2, t3));
        total.push(ms(t0, t3));
    }
    Ok([stats(&open), stats(&rec), stats(&close), stats(&total)])
}

fn main() -> Result<()> {
    let a = args()?;
    WARM.store(a.warm, Ordering::Relaxed);
    std::fs::create_dir_all(&a.scratch)?;
    let mut ids = Ids(0);
    let mut opens_table = Vec::new();
    let mut tables = Vec::new();
    let mut process_table = Vec::new();
    for world in &a.worlds {
        let label = world
            .file_name()
            .map_or("world".into(), |n| n.to_string_lossy().into_owned());
        let responses = world.join("responses.jsonl");
        let text = std::fs::read_to_string(&responses)
            .with_context(|| format!("reading {}", responses.display()))?;
        let mut tabs: Vec<Value> = Vec::new();
        for line in text.lines() {
            let v: Value = serde_json::from_str(line)?;
            if v["kind"] == "stash" {
                tabs.push(v["body"].clone());
            }
        }
        drop(text);
        ensure!(
            tabs.len() > 2,
            "{} holds {} tabs",
            responses.display(),
            tabs.len()
        );
        let mut counts: Vec<usize> = tabs
            .iter()
            .map(|t| t["stash"]["items"].as_array().map_or(0, Vec::len))
            .collect();
        let total: usize = counts.iter().sum();
        counts.sort();
        let mut hist: Vec<(usize, usize)> = Vec::new();
        for &c in &counts {
            match hist.last_mut() {
                Some((v, k)) if *v == c => *k += 1,
                _ => hist.push((c, 1)),
            }
        }
        // The typical tab: the middle one of the world's order, which no
        // earlier tool re-landed (the first tab is `landed-tab`'s).
        let typical = tabs[tabs.len() / 2].clone();
        let largest = tabs
            .iter()
            .max_by_key(|t| t["stash"]["items"].as_array().map_or(0, Vec::len))
            .expect("tabs")
            .clone();
        let copy = a.scratch.join(format!("{label}-copy"));

        // ---- open
        let facts = fresh_copy(world, &copy)?;
        let size_mb = std::fs::metadata(&facts)?.len() as f64 / 1e6;
        let mut opens = Vec::with_capacity(a.opens);
        for _ in 0..a.opens {
            let started = Instant::now();
            let store = Store::open(&facts)?;
            opens.push(started.elapsed().as_secs_f64() * 1e3);
            drop(store);
        }
        opens_table.push((label.clone(), total, tabs.len(), size_mb, stats(&opens)));
        eprintln!(
            "{label}: {total} items in {} tabs, items per tab {:?} (value, tabs); facts file {size_mb:.0} MB",
            tabs.len(),
            hist
        );

        // ---- record
        let mut rows = Vec::new();
        let typical_n = typical["stash"]["items"].as_array().map_or(0, Vec::len);
        let largest_n = largest["stash"]["items"].as_array().map_or(0, Vec::len);
        let mut sizes: Vec<(&'static str, Value, bool)> = vec![("typical", typical.clone(), true)];
        if largest_n > typical_n {
            sizes.push(("largest", largest, true));
        }
        sizes.push((
            "full quad",
            quad_tab(&tabs, &tab_id(&typical), &mut ids),
            false,
        ));
        for (which, base, in_world) in &sizes {
            for case in [Case::Unchanged, Case::Changed, Case::FreshIds, Case::NewTab] {
                let row = run_case(world, &copy, case, which, base, *in_world, a.reps, &mut ids)?;
                eprintln!(
                    "  {} / {which} ({}): median {:.2} ms",
                    case.name(),
                    row.items,
                    row.stats.median
                );
                rows.push(row);
            }
        }
        let mut shaped = Vec::new();
        for case in [Case::Unchanged, Case::Changed] {
            shaped.push((
                case,
                typical_n,
                run_process_shaped(world, &copy, case, &typical, a.reps)?,
            ));
        }
        process_table.push((label.clone(), shaped));
        tables.push((label, total, rows, hist));
        if !a.keep {
            std::fs::remove_dir_all(&copy)?;
        }
    }

    let probe = fsync_probe(&a.scratch, a.opens)?;
    println!(
        "Copies under {}, OS page cache {} (`--cache`), {} reps after the first.\n",
        a.scratch.display(),
        if a.warm {
            "warm: each copy read through once before timing"
        } else {
            "as the copy left it"
        },
        a.reps
    );
    println!("## The scratch disk, apart from SQLite\n");
    println!(
        "`sync_data` of a fresh 4 KiB file in {}: first {:.2} ms, median {:.2} ms, p95 {:.2} ms, max {:.2} ms ({} after the first)\n",
        a.scratch.display(),
        probe.first,
        probe.median,
        probe.p95,
        probe.max,
        probe.n
    );
    println!("## Store::open\n");
    println!(
        "| World | Items | Tabs | Facts file | First open | Median | p95 | Max | Opens after the first |"
    );
    println!("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
    for (label, total, tabs, mb, s) in &opens_table {
        println!(
            "| {label} | {total} | {tabs} | {mb:.0} MB | {:.2} ms | {:.2} ms | {:.2} ms | {:.2} ms | {} |",
            s.first, s.median, s.p95, s.max, s.n
        );
    }
    println!("\n## Store::record, one stash-tab response\n");
    println!(
        "| World | Case | Tab | Items | First after open | Median | p95 | Max | Reps after the first | WAL frames, first |"
    );
    println!("| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
    for (label, _, rows, _) in &tables {
        for r in rows {
            let s = &r.stats;
            println!(
                "| {label} | {} | {} | {} | {:.2} | {:.2} | {:.2} | {:.2} | {} | {} |",
                r.case.name(),
                r.tab,
                r.items,
                s.first,
                s.median,
                s.p95,
                s.max,
                s.n,
                r.wal_frames_first
            );
        }
    }
    println!("\n## A short-lived process: open, one record, close, each rep\n");
    println!(
        "Median / p95 / max in ms over the reps after the first; the first rep's own time in brackets.\n"
    );
    println!("| World | Case | Items | Open | Record | Close | Total |");
    println!("| --- | --- | ---: | ---: | ---: | ---: | ---: |");
    for (label, shaped) in &process_table {
        for (case, n, parts) in shaped {
            let cell = |s: &Stats| {
                format!(
                    "{:.2} / {:.2} / {:.2} ({:.2})",
                    s.median, s.p95, s.max, s.first
                )
            };
            println!(
                "| {label} | {} | {n} | {} | {} | {} | {} |",
                case.name(),
                cell(&parts[0]),
                cell(&parts[1]),
                cell(&parts[2]),
                cell(&parts[3])
            );
        }
    }
    println!("\n## Items per tab\n");
    for (label, total, _, hist) in &tables {
        let shown: Vec<String> = hist
            .iter()
            .map(|(v, k)| format!("{k} tabs of {v}"))
            .collect();
        println!("- {label}: {total} items; {}", shown.join(", "));
    }
    Ok(())
}
