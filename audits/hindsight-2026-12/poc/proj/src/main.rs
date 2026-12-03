//! PROOF OF CONCEPT, not a product: a persisted, per-tab, columnar projection
//! of a facts store, found only by a key equal to what it was derived from
//! (tab, the response that last wrote it, the deriver's version), so it
//! cannot be read stale; missing or outdated segments are rebuilt lazily by
//! whichever reader meets them. It reads the existing store's own SQLite
//! file read-only and writes only its own cache file.
//!
//! It implements a deliberately small slice of the search: enough to answer
//! five of the benchmark asks with the same totals as `acq search`, so the
//! storage substrate can be timed against the load-and-derive-everything
//! path. The query language, the three-valued answer and the reference
//! tables beyond one total are NOT reimplemented here.

use rusqlite::{Connection, OpenFlags, params};
use std::collections::HashMap;
use std::time::Instant;

const DERIVER: i64 = 1; // bump = every segment's key misses = lazy rebuild
const LEAVES_OUT: [&str; 2] = ["crucibleMods", "utilityMods"];

fn fnv(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() { h ^= *b as u64; h = h.wrapping_mul(0x100000001b3); }
    h
}

/// One displayed row -> (template, first number). `[Tag|Display]` reduced,
/// a signed number with thousands separators is one `#`.
fn template(row: &str, out: &mut String) -> f64 {
    out.clear();
    let b = row.as_bytes();
    let (mut i, mut first, mut seen) = (0usize, 0f64, false);
    while i < b.len() {
        let c = b[i];
        if c == b'[' {
            if let Some(end) = row[i..].find(']') {
                let inner = &row[i + 1..i + end];
                let shown = inner.rsplit('|').next().unwrap_or(inner);
                // the display text may itself hold numbers: recurse once
                let mut t = String::new();
                let v = template(shown, &mut t);
                if !seen && t.contains('#') { first = v; seen = true; }
                out.push_str(&t);
                i += end + 1;
                continue;
            }
        }
        let digit = c.is_ascii_digit();
        let sign = (c == b'+' || c == b'-') && i + 1 < b.len() && b[i + 1].is_ascii_digit();
        if digit || sign {
            let start = i;
            i += 1;
            while i < b.len() && (b[i].is_ascii_digit()
                || ((b[i] == b',' || b[i] == b'.') && i + 1 < b.len() && b[i + 1].is_ascii_digit())) { i += 1; }
            if !seen {
                let n: String = row[start..i].chars().filter(|c| *c != ',' && *c != '+').collect();
                first = n.parse().unwrap_or(0.0);
                seen = true;
            }
            out.push('#');
            continue;
        }
        let ch = row[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    first
}

#[derive(Default)]
struct Seg {
    rarity: Vec<u8>, ilvl: Vec<u16>, line_end: Vec<u32>, text_end: Vec<u32>, rowid: Vec<i64>,
    tmpl: Vec<u64>, arg1: Vec<f64>, source: Vec<u8>, text: Vec<u8>,
}

fn rarity_code(r: Option<&str>) -> u8 {
    match r { Some("Normal") => 0, Some("Magic") => 1, Some("Rare") => 2, Some("Unique") => 3, _ => 255 }
}

impl Seg {
    fn push_item(&mut self, rowid: i64, body: &str, scratch: &mut String) {
        let v: serde_json::Value = serde_json::from_str(body).unwrap_or(serde_json::Value::Null);
        let o = v.as_object();
        let get = |k: &str| o.and_then(|o| o.get(k));
        self.rowid.push(rowid);
        self.rarity.push(rarity_code(get("rarity").and_then(|r| r.as_str())));
        self.ilvl.push(get("ilvl").and_then(|x| x.as_u64()).unwrap_or(0) as u16);
        for k in ["name", "typeLine", "baseType"] {
            if let Some(s) = get(k).and_then(|s| s.as_str()) { self.text.extend_from_slice(s.as_bytes()); self.text.push(b'\n'); }
        }
        if let Some(o) = o {
            for (k, val) in o {
                if !k.ends_with("Mods") { continue; }
                let Some(arr) = val.as_array() else { continue };
                let src = if LEAVES_OUT.contains(&k.as_str()) { 1u8 } else { 0u8 };
                for m in arr {
                    let Some(m) = m.as_str() else { continue };
                    for row in m.split('\n') {
                        let row = row.trim_end_matches('\r');
                        if row.is_empty() { continue; }
                        let a = template(row, scratch);
                        self.tmpl.push(fnv(scratch)); self.arg1.push(a); self.source.push(src);
                        self.text.extend_from_slice(row.as_bytes()); self.text.push(b'\n');
                    }
                }
            }
        }
        self.line_end.push(self.tmpl.len() as u32);
        self.text_end.push(self.text.len() as u32);
    }
    /// columns blob (everything but text), little-endian
    fn cols(&self) -> Vec<u8> {
        let (n, m) = (self.rowid.len(), self.tmpl.len());
        let mut b = Vec::with_capacity(8 + n * 19 + m * 17);
        b.extend((n as u32).to_le_bytes()); b.extend((m as u32).to_le_bytes());
        b.extend(&self.rarity);
        for x in &self.ilvl { b.extend(x.to_le_bytes()); }
        for x in &self.line_end { b.extend(x.to_le_bytes()); }
        for x in &self.text_end { b.extend(x.to_le_bytes()); }
        for x in &self.rowid { b.extend(x.to_le_bytes()); }
        for x in &self.tmpl { b.extend(x.to_le_bytes()); }
        for x in &self.arg1 { b.extend(x.to_le_bytes()); }
        b.extend(&self.source);
        b
    }
}

#[derive(Default)]
struct Corpus { s: Seg }

impl Corpus {
    fn append(&mut self, cols: &[u8], text: Option<&[u8]>) {
        let rd32 = |o: usize| u32::from_le_bytes(cols[o..o + 4].try_into().unwrap());
        let (n, m) = (rd32(0) as usize, rd32(4) as usize);
        let (lbase, tbase) = (self.s.tmpl.len() as u32, self.s.text.len() as u32);
        let mut o = 8;
        self.s.rarity.extend_from_slice(&cols[o..o + n]); o += n;
        self.s.ilvl.extend(cols[o..o + 2 * n].chunks_exact(2).map(|c| u16::from_le_bytes(c.try_into().unwrap()))); o += 2 * n;
        self.s.line_end.extend(cols[o..o + 4 * n].chunks_exact(4).map(|c| lbase + u32::from_le_bytes(c.try_into().unwrap()))); o += 4 * n;
        self.s.text_end.extend(cols[o..o + 4 * n].chunks_exact(4).map(|c| tbase + u32::from_le_bytes(c.try_into().unwrap()))); o += 4 * n;
        self.s.rowid.extend(cols[o..o + 8 * n].chunks_exact(8).map(|c| i64::from_le_bytes(c.try_into().unwrap()))); o += 8 * n;
        self.s.tmpl.extend(cols[o..o + 8 * m].chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap()))); o += 8 * m;
        self.s.arg1.extend(cols[o..o + 8 * m].chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap()))); o += 8 * m;
        self.s.source.extend_from_slice(&cols[o..o + m]);
        if let Some(t) = text { self.s.text.extend_from_slice(t); }
    }
    fn lines(&self, i: usize) -> std::ops::Range<usize> {
        (if i == 0 { 0 } else { self.s.line_end[i - 1] as usize })..self.s.line_end[i] as usize
    }
    fn text(&self, i: usize) -> &str {
        let a = if i == 0 { 0 } else { self.s.text_end[i - 1] as usize };
        std::str::from_utf8(&self.s.text[a..self.s.text_end[i] as usize]).unwrap_or("")
    }
}

fn open_facts(p: &str) -> Connection {
    Connection::open_with_flags(p, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX).unwrap()
}
fn open_proj(p: &str) -> Connection {
    let c = Connection::open(p).unwrap();
    c.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;
        CREATE TABLE IF NOT EXISTS seg(location TEXT PRIMARY KEY, response INTEGER NOT NULL,
            deriver INTEGER NOT NULL, cols BLOB NOT NULL, text BLOB NOT NULL) WITHOUT ROWID;
        CREATE TABLE IF NOT EXISTS meta(k TEXT PRIMARY KEY, v INTEGER NOT NULL) WITHOUT ROWID;").unwrap();
    c
}

/// What each live location's segment must be keyed by: the response that
/// last wrote it. One pass over the partial live index.
fn wanted(facts: &Connection) -> Vec<(String, i64)> {
    let mut st = facts.prepare_cached(
        "SELECT location_kind || '/' || location_id, MAX(seen_response) FROM items WHERE removed_at IS NULL GROUP BY location_kind, location_id").unwrap();
    st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<i64>>(1)?.unwrap_or(0)))).unwrap().map(|r| r.unwrap()).collect()
}

fn derive_location(facts: &Connection, loc: &str) -> Seg {
    let mut seg = Seg::default();
    let mut scratch = String::new();
    let mut st = facts.prepare_cached(
        "SELECT rowid, json FROM items WHERE location_kind = ?1 AND location_id = ?2 AND removed_at IS NULL ORDER BY id").unwrap();
    let (kind, id) = loc.split_once('/').unwrap();
    let mut rows = st.query([kind, id]).unwrap();
    while let Some(r) = rows.next().unwrap() {
        let body = r.get_ref(1).unwrap().as_str().unwrap();
        seg.push_item(r.get(0).unwrap(), body, &mut scratch);
    }
    seg
}

/// Bring the cache level with the facts; returns (segments rebuilt, removed).
fn sync(facts: &Connection, proj: &Connection) -> (usize, usize) {
    // The store's revision is one row (the newest response). While it equals
    // the one the cache was levelled at, under the same deriver, nothing moved.
    let rev: i64 = facts.query_row("SELECT COALESCE(MAX(id),0) FROM responses", [], |r| r.get(0)).unwrap();
    let at: Option<i64> = proj.query_row("SELECT v FROM meta WHERE k = 'revision'", [], |r| r.get(0)).ok();
    let der: Option<i64> = proj.query_row("SELECT v FROM meta WHERE k = 'deriver'", [], |r| r.get(0)).ok();
    if at == Some(rev) && der == Some(DERIVER) { return (0, 0); }
    let r = sync_locations(facts, proj);
    proj.execute("INSERT OR REPLACE INTO meta VALUES ('revision', ?1), ('deriver', ?2)", params![rev, DERIVER]).unwrap();
    r
}
fn sync_locations(facts: &Connection, proj: &Connection) -> (usize, usize) {
    let want = wanted(facts);
    let mut have: HashMap<String, (i64, i64)> = HashMap::new();
    {
        let mut st = proj.prepare("SELECT location, response, deriver FROM seg").unwrap();
        for r in st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?))).unwrap() {
            let (l, a, b) = r.unwrap(); have.insert(l, (a, b));
        }
    }
    let stale: Vec<&(String, i64)> = want.iter().filter(|(l, r)| have.get(l) != Some(&(*r, DERIVER))).collect();
    let gone: Vec<String> = { let w: std::collections::HashSet<&str> = want.iter().map(|x| x.0.as_str()).collect();
        have.keys().filter(|k| !w.contains(k.as_str())).cloned().collect() };
    if stale.is_empty() && gone.is_empty() { return (0, 0); }
    proj.execute_batch("BEGIN IMMEDIATE").unwrap();
    for (loc, resp) in &stale {
        let seg = derive_location(facts, loc);
        proj.execute("INSERT OR REPLACE INTO seg VALUES (?1,?2,?3,?4,?5)", params![loc, resp, DERIVER, seg.cols(), seg.text]).unwrap();
    }
    for g in &gone { proj.execute("DELETE FROM seg WHERE location = ?1", [g]).unwrap(); }
    proj.execute_batch("COMMIT").unwrap();
    (stale.len(), gone.len())
}

fn load(proj: &Connection, texts: bool) -> Corpus {
    let mut c = Corpus::default();
    let sql = if texts { "SELECT cols, text FROM seg ORDER BY location" } else { "SELECT cols FROM seg ORDER BY location" };
    let mut st = proj.prepare(sql).unwrap();
    let mut rows = st.query([]).unwrap();
    while let Some(r) = rows.next().unwrap() {
        let cols = r.get_ref(0).unwrap().as_blob().unwrap();
        let text = if texts { Some(r.get_ref(1).unwrap().as_blob().unwrap()) } else { None };
        c.append(cols, text);
    }
    c
}

/// The reference table the real search ships, read as it is: one total's rows.
fn total_weights(toml_path: &str, name: &str) -> HashMap<u64, f64> {
    let t: toml::Table = std::fs::read_to_string(toml_path).unwrap().parse().unwrap();
    let mut w = HashMap::new();
    for tot in t["total"].as_array().unwrap() {
        if tot["name"].as_str() != Some(name) { continue; }
        for row in tot["rows"].as_array().unwrap() {
            let weight = row["weight"].as_float().or(row["weight"].as_integer().map(|i| i as f64)).unwrap();
            w.insert(fnv(row["template"].as_str().unwrap()), weight);
        }
    }
    w
}

enum Q { All, Line(u64, f64), Total(HashMap<u64, f64>, f64), RareIlvl(u16), Text(regex::Regex) }

fn parse_q(name: &str, totals: &str) -> Q {
    match name {
        "all" => Q::All,
        "life90" => Q::Line(fnv("# to maximum Life"), 90.0),
        "eleres80" => Q::Total(total_weights(totals, "total_ele_res"), 80.0),
        "rare84" => Q::RareIlvl(84),
        "regex" => Q::Text(regex::RegexBuilder::new("explo(de|sion)s?").case_insensitive(true).build().unwrap()),
        _ => panic!("unknown ask {name}"),
    }
}

fn eval(c: &Corpus, q: &Q) -> Vec<u32> {
    let n = c.s.rowid.len();
    let mut hits = Vec::new();
    match q {
        Q::All => hits.extend(0..n as u32),
        Q::Line(t, min) => for i in 0..n {
            if c.lines(i).any(|l| c.s.tmpl[l] == *t && c.s.arg1[l] >= *min) { hits.push(i as u32); }
        },
        Q::Total(w, min) => for i in 0..n {
            let (mut sum, mut any) = (0.0, false);
            for l in c.lines(i) {
                if c.s.source[l] == 1 { continue; }
                if let Some(wt) = w.get(&c.s.tmpl[l]) { sum += wt * c.s.arg1[l]; any = true; }
            }
            if any && sum >= *min { hits.push(i as u32); }
        },
        Q::RareIlvl(min) => for i in 0..n {
            if c.s.rarity[i] == 2 && c.s.ilvl[i] >= *min { hits.push(i as u32); }
        },
        Q::Text(re) => for i in 0..n { if re.is_match(c.text(i)) { hits.push(i as u32); } },
    }
    hits
}

fn rss_mb() -> f64 {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    s.lines().find(|l| l.starts_with("VmRSS")).and_then(|l| l.split_whitespace().nth(1)).and_then(|k| k.parse::<f64>().ok()).unwrap_or(0.0) / 1024.0
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (cmd, facts_p, proj_p) = (a[1].as_str(), a[2].as_str(), a[3].as_str());
    let facts = open_facts(facts_p);
    let proj = open_proj(proj_p);
    match cmd {
        "build" => {
            let t = Instant::now();
            let (built, gone) = sync(&facts, &proj);
            println!("built {built} segments, dropped {gone}, in {:.1} ms", t.elapsed().as_secs_f64() * 1e3);
        }
        "query" => {
            // the whole cold path a CLI ask would pay: key check, lazy rebuild, load, evaluate, fetch rows
            let q = parse_q(&a[4], &a[5]);
            let (built, _) = sync(&facts, &proj);
            let c = load(&proj, matches!(q, Q::Text(_)));
            let hits = eval(&c, &q);
            let mut st = facts.prepare("SELECT id, name, type_line FROM items WHERE rowid = ?1").unwrap();
            let mut out = String::new();
            for h in hits.iter().take(10) {
                let (id, name, tl): (String, Option<String>, Option<String>) =
                    st.query_row([c.s.rowid[*h as usize]], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap();
                out.push_str(&format!("{} {} {}\n", id, name.unwrap_or_default(), tl.unwrap_or_default()));
            }
            println!("{{\"matched\":{},\"items\":{},\"rebuilt\":{}}}", hits.len(), c.s.rowid.len(), built);
            if a.len() > 6 { print!("{out}"); }
        }
        "bench" => {
            let totals = &a[4];
            let t = Instant::now(); let want = wanted(&facts); let keycheck = t.elapsed();
            let t = Instant::now(); let c = load(&proj, false); let l1 = t.elapsed();
            let r1 = rss_mb();
            let t = Instant::now(); let ct = load(&proj, true); let l2 = t.elapsed();
            println!("locations {} | key check {:.2} ms | load columns {:.2} ms (RSS {:.1} MB) | load columns+text {:.2} ms | items {} lines {}",
                want.len(), keycheck.as_secs_f64() * 1e3, l1.as_secs_f64() * 1e3, r1, l2.as_secs_f64() * 1e3, c.s.rowid.len(), c.s.tmpl.len());
            for name in ["all", "life90", "eleres80", "rare84", "regex"] {
                let q = parse_q(name, totals);
                let cc = if name == "regex" { &ct } else { &c };
                let iters = 50;
                let t = Instant::now(); let mut m = 0;
                for _ in 0..iters { m = eval(cc, &q).len(); }
                println!("  warm {name:9} matched {m:7}  {:.3} ms/ask", t.elapsed().as_secs_f64() * 1e3 / iters as f64);
            }
            println!("  RSS with both corpora held {:.1} MB", rss_mb());
        }
        "touch" => {
            // what one landed tab costs a resident reader: re-derive that tab, replace its segment
            let loc: String = proj.query_row("SELECT location FROM seg LIMIT 1", [], |r| r.get(0)).unwrap();
            let loc = &loc;
            let t = Instant::now();
            let seg = derive_location(&facts, loc);
            let d = t.elapsed();
            let t = Instant::now();
            proj.execute("INSERT OR REPLACE INTO seg VALUES (?1,(SELECT response FROM seg WHERE location=?1),?2,?3,?4)", params![loc, DERIVER, seg.cols(), seg.text]).unwrap();
            println!("one tab of {} items: derive {:.2} ms, write {:.2} ms", seg.rowid.len(), d.as_secs_f64() * 1e3, t.elapsed().as_secs_f64() * 1e3);
        }
        "export" => {
            // the same derivation as plain tables: a read-only, versioned view any SQL tool can ask
            let (out_p, totals) = (&a[4], &a[5]);
            let _ = std::fs::remove_file(out_p);
            let out = Connection::open(out_p).unwrap();
            out.execute_batch("PRAGMA journal_mode=OFF; PRAGMA synchronous=OFF; BEGIN;
                CREATE TABLE item(n INTEGER PRIMARY KEY, id TEXT, tab TEXT, name TEXT, type_line TEXT, rarity TEXT, ilvl INTEGER);
                CREATE TABLE line(item INTEGER, source TEXT, template TEXT, arg1 REAL);
                CREATE TABLE total(name TEXT, template TEXT, weight REAL);").unwrap();
            let t = Instant::now();
            let mut scratch = String::new();
            let mut st = facts.prepare("SELECT i.rowid, i.id, COALESCE(t.name, i.location_id), i.name, i.type_line, i.rarity, i.json
                FROM items i LEFT JOIN tabs t ON t.id = i.location_id WHERE i.removed_at IS NULL").unwrap();
            let mut rows = st.query([]).unwrap();
            let mut ins_i = out.prepare("INSERT INTO item VALUES (?1,?2,?3,?4,?5,?6,?7)").unwrap();
            let mut ins_l = out.prepare("INSERT INTO line VALUES (?1,?2,?3,?4)").unwrap();
            while let Some(r) = rows.next().unwrap() {
                let n: i64 = r.get(0).unwrap();
                let v: serde_json::Value = serde_json::from_str(r.get_ref(6).unwrap().as_str().unwrap()).unwrap();
                ins_i.execute(params![n, r.get::<_, String>(1).unwrap(), r.get::<_, Option<String>>(2).unwrap(), r.get::<_, Option<String>>(3).unwrap(),
                    r.get::<_, Option<String>>(4).unwrap(), r.get::<_, Option<String>>(5).unwrap(), v.get("ilvl").and_then(|x| x.as_i64())]).unwrap();
                for (k, val) in v.as_object().unwrap() {
                    if !k.ends_with("Mods") { continue; }
                    let Some(arr) = val.as_array() else { continue };
                    for m in arr { if let Some(m) = m.as_str() { for row in m.split('\n') {
                        if row.is_empty() { continue; }
                        let a1 = template(row, &mut scratch);
                        ins_l.execute(params![n, k.trim_end_matches("Mods"), scratch, a1]).unwrap();
                    } } }
                }
            }
            let tt: toml::Table = std::fs::read_to_string(totals).unwrap().parse().unwrap();
            for tot in tt["total"].as_array().unwrap() {
                let Some(rows) = tot.get("rows").and_then(|r| r.as_array()) else { continue };
                for row in rows {
                    let (Some(tm), Some(w)) = (row.get("template").and_then(|x| x.as_str()), row.get("weight")) else { continue };
                    if row.get("source").is_some() || row.get("flag").is_some() || row.get("not_on").is_some() || row.get("slot").and_then(|s| s.as_str()) != Some("arg1") { continue; }
                    let w = w.as_float().or(w.as_integer().map(|i| i as f64)).unwrap();
                    out.execute("INSERT INTO total VALUES (?1,?2,?3)", params![tot["name"].as_str().unwrap(), tm, w]).unwrap();
                }
            }
            drop(ins_i); drop(ins_l);
            out.execute_batch("CREATE INDEX line_t ON line(template, arg1); CREATE INDEX line_i ON line(item); CREATE INDEX total_t ON total(template); COMMIT;").unwrap();
            println!("exported in {:.0} ms", t.elapsed().as_secs_f64() * 1e3);
        }
        _ => panic!("build|query|bench|touch|export"),
    }
}
