//! Spike (corpus layout investigation, not for the tree): what repeats in
//! a held corpus above one string. Loads the pc live corpus of a world as
//! `corpus-bytes.rs` does and prints JSON lines of counts: whole lines,
//! properties, lists and bodies as values, string namespaces, shape
//! histograms, the lines whose text is not their template refilled and
//! why, and a normalised form's bytes. Never a text of an item but a
//! game's template (`census` mode); `explore` prints failing lines whole
//! and is run over synthetic worlds alone.
//!
//! ```sh
//! spike-census <census|explore> <store-dir>
//! ```

use std::collections::{BTreeMap, HashMap};
use std::hash::{DefaultHasher, Hasher};
use std::io::Write;

use acquisition_search::corpus::{Held, Named, Place, Split};
use acquisition_search::derive::{Line, Part, Property, Row, Unread};
use acquisition_search::answer::Membership;
use acquisition_search::{Classed, Corpus, Priced, Realm};
use acquisition_store::{Annotations, Index, Store, annotations_path};
use serde_json::{Value, json};

type Failed = Box<dyn std::error::Error>;

const SEED: u64 = 7;
const SEEN: [usize; 5] = [1_000, 2_000, 5_000, 10_000, 20_000];

fn out(line: Value) {
    let mut o = std::io::stdout().lock();
    let _ = writeln!(o, "{line}");
}

// ---- a canonical encoding, hashed to 128 bits ----------------------------------------------------

#[derive(Default)]
struct Enc(Vec<u8>);

impl Enc {
    fn s(&mut self, s: &str) -> &mut Self {
        self.0.extend((s.len() as u32).to_le_bytes());
        self.0.extend(s.as_bytes());
        self
    }
    fn os(&mut self, s: &Option<String>) -> &mut Self {
        match s {
            None => self.0.push(0),
            Some(s) => {
                self.0.push(1);
                self.s(s);
            }
        }
        self
    }
    fn i(&mut self, n: i64) -> &mut Self {
        self.0.extend(n.to_le_bytes());
        self
    }
    fn oi(&mut self, n: Option<i64>) -> &mut Self {
        match n {
            None => self.0.push(0),
            Some(n) => {
                self.0.push(1);
                self.i(n);
            }
        }
        self
    }
    fn u(&mut self, n: usize) -> &mut Self {
        self.i(n as i64)
    }
    fn b(&mut self, b: bool) -> &mut Self {
        self.0.push(b as u8);
        self
    }
    fn nums(&mut self, v: &[Option<f64>]) -> &mut Self {
        self.u(v.len());
        for n in v {
            match n {
                None => self.0.push(0),
                Some(n) => {
                    self.0.push(1);
                    self.0.extend(n.to_bits().to_le_bytes());
                }
            }
        }
        self
    }
    fn strs(&mut self, v: &[String]) -> &mut Self {
        self.u(v.len());
        v.iter().for_each(|s| {
            self.s(s);
        });
        self
    }
    fn key(&self) -> u128 {
        let mut a = DefaultHasher::new();
        a.write(&self.0);
        let mut b = DefaultHasher::new();
        b.write(b"salt");
        b.write(&self.0);
        ((a.finish() as u128) << 64) | b.finish() as u128
    }
}

fn line_enc(e: &mut Enc, l: &Line) {
    let Line {
        source,
        flags,
        flags_unread,
        flags_unknown,
        template,
        numbers,
        text,
        rows,
    } = l;
    e.s(source).strs(flags).b(*flags_unread).strs(flags_unknown).s(template).nums(numbers).s(text);
    e.u(rows.len());
    for Row { template, numbers, first } in rows {
        e.s(template).nums(numbers).oi(first.map(|f| f as i64));
    }
}

fn property_enc(e: &mut Enc, p: &Property) {
    let Property { array, name, values, text, pieces, divided } = p;
    e.s(array).s(name).strs(values).s(text).u(pieces.len());
    for piece in pieces {
        e.s(&piece.text).oi(piece.value.map(|v| v as i64));
    }
    e.b(*divided);
}

fn unread_enc(e: &mut Enc, u: &Unread) {
    // Part is Debug; its words are closed or the body's keys
    e.s(&format!("{:?}", u.part)).s(&u.problem).oi(u.line.map(|v| v as i64)).os(&u.name).oi(u.socket.map(|v| v as i64));
}

/// Everything of the item but its facts and its cell.
fn body_enc(h: &Held, with_note: bool) -> u128 {
    let i = &h.item;
    let mut e = Enc::default();
    e.os(&i.name).os(&i.typeline).os(&i.base).os(&i.rarity).os(&i.frame).oi(i.ilvl).os(&i.item_level)
        .oi(i.stack).oi(i.reqlevel);
    if with_note {
        e.os(&i.note);
    }
    e.os(&i.descr).u(i.texts.len());
    for (k, v) in &i.texts {
        e.s(k).s(v);
    }
    e.os(&i.monster_level).oi(i.unidentified_tier).os(&i.icon).strs(&i.flags);
    e.u(i.properties.len());
    i.properties.iter().for_each(|p| property_enc(&mut e, p));
    e.u(i.requirements.len());
    i.requirements.iter().for_each(|p| property_enc(&mut e, p));
    e.os(&i.requires).u(i.lines.len());
    i.lines.iter().for_each(|l| line_enc(&mut e, l));
    match &i.sockets {
        None => {
            e.b(false);
        }
        Some(s) => {
            e.b(true).u(s.len());
            for s in s {
                e.oi(s.group).os(&s.colour).b(s.colour_unread).os(&s.kind);
            }
        }
    }
    e.u(i.unread.len());
    i.unread.iter().for_each(|u| unread_enc(&mut e, u));
    e.key()
}

// ---- a table of distinct values ------------------------------------------------------------------

/// A set of values: occurrences, the distinct ones, and the bytes a
/// normalised table holds for each distinct one (its entry, by the
/// model's rule), with the distinct count and bytes at each checkpoint.
#[derive(Default)]
struct Table {
    occurrences: u64,
    seen: HashMap<u128, u32>,
    /// The sum of the occurrences' lengths (a string namespace's bytes).
    text_bytes: u64,
    /// The distinct ones' entries' bytes.
    entry_bytes: u64,
    at: Vec<(usize, usize, u64)>,
}

impl Table {
    /// Count an occurrence; `entry` is asked only for a new value. True
    /// where the value is new.
    fn add(&mut self, key: u128, entry: impl FnOnce() -> u64) -> bool {
        self.occurrences += 1;
        let c = self.seen.entry(key).or_insert(0);
        *c += 1;
        if *c == 1 {
            self.entry_bytes += entry();
            true
        } else {
            false
        }
    }

    fn text(&mut self, s: &str) -> bool {
        self.text_bytes += s.len() as u64;
        let mut e = Enc::default();
        e.s(s);
        self.add(e.key(), || s.len() as u64)
    }

    fn json(&self) -> Value {
        let shared = self.seen.values().filter(|&&c| c > 1).count();
        let in_shared: u64 = self.seen.values().filter(|&&c| c > 1).map(|&c| c as u64).sum();
        let n = self.seen.len().max(1) as f64;
        json!({ "occurrences": self.occurrences, "distinct": self.seen.len(),
                "distinct_share": self.seen.len() as f64 / self.occurrences.max(1) as f64,
                "distinct_repeated": shared, "occurrences_of_repeated": in_shared,
                "text_bytes": self.text_bytes, "entry_bytes": self.entry_bytes,
                "mean_entry": self.entry_bytes as f64 / n,
                "mean_text_len": self.text_bytes as f64 / self.occurrences.max(1) as f64,
                "at": self.at.iter().map(|(n, d, b)| json!([n, d, b])).collect::<Vec<_>>(),
                "fit": fit(&self.at) })
    }
}

/// distinct ≈ a·n^b by least squares in log-log over the checkpoints; and
/// the slope of the last segment, and the bytes' fit beside it.
fn fit(at: &[(usize, usize, u64)]) -> Value {
    let pts: Vec<(f64, f64, f64)> = at
        .iter()
        .filter(|(_, d, _)| *d > 0)
        .map(|(n, d, b)| ((*n as f64).ln(), (*d as f64).ln(), (*b.max(&1) as f64).ln()))
        .collect();
    if pts.len() < 2 {
        return Value::Null;
    }
    let ls = |ys: &dyn Fn(&(f64, f64, f64)) -> f64| {
        let k = pts.len() as f64;
        let mx = pts.iter().map(|p| p.0).sum::<f64>() / k;
        let my = pts.iter().map(ys).sum::<f64>() / k;
        let sxy: f64 = pts.iter().map(|p| (p.0 - mx) * (ys(p) - my)).sum();
        let sxx: f64 = pts.iter().map(|p| (p.0 - mx).powi(2)).sum();
        let b = sxy / sxx;
        ((my - b * mx).exp(), b)
    };
    let (a, b) = ls(&|p| p.1);
    let (ab, bb) = ls(&|p| p.2);
    let l = pts.len();
    let last = (pts[l - 1].1 - pts[l - 2].1) / (pts[l - 1].0 - pts[l - 2].0);
    let last_b = (pts[l - 1].2 - pts[l - 2].2) / (pts[l - 1].0 - pts[l - 2].0);
    json!({ "a": a, "b": b, "last_b": last, "bytes_a": ab, "bytes_b": bb, "bytes_last_b": last_b })
}

// ---- the refill rule (corpus-bytes.rs's `restated`, copied) -------------------------------------

fn restated(l: &Line) -> bool {
    let mut numbers = l.numbers.iter();
    let mut made = String::with_capacity(l.text.len());
    for c in l.template.chars() {
        if c != '#' {
            made.push(c);
            continue;
        }
        match numbers.next() {
            Some(Some(n)) if n.fract() == 0.0 && n.abs() < 1e15 => made.push_str(&format!("{n:.0}")),
            Some(Some(n)) => made.push_str(&n.to_string()),
            _ => return false,
        }
    }
    numbers.next().is_none() && made == l.text
}

/// The text's piece at each slot of the template, where the template's
/// words are found in the text around them in order; none where they are
/// not.
fn slots<'a>(template: &str, text: &'a str) -> Option<Vec<&'a str>> {
    let lits: Vec<&str> = template.split('#').collect();
    let mut rest = text.strip_prefix(lits[0])?;
    let mut got = Vec::new();
    for (k, lit) in lits.iter().enumerate().skip(1) {
        let last = k == lits.len() - 1;
        let at = if last {
            if !rest.ends_with(lit) {
                return None;
            }
            rest.len() - lit.len()
        } else if lit.is_empty() {
            // two adjacent slots: cannot split; take none
            return None;
        } else {
            rest.find(lit)?
        };
        got.push(&rest[..at]);
        rest = &rest[at + lit.len()..];
    }
    Some(got)
}

/// What a slot's piece is, against its number.
fn slot_kind(piece: &str, n: Option<f64>) -> &'static str {
    let Some(n) = n else {
        if piece.contains('(') || piece.contains('-') && piece.len() > 1 && !piece.starts_with('-') {
            return "unread: a range";
        }
        if piece.chars().any(|c| c.is_ascii_digit()) {
            return "unread: digits";
        }
        return "unread: a word";
    };
    let plain = if n.fract() == 0.0 && n.abs() < 1e15 { format!("{n:.0}") } else { n.to_string() };
    if piece == plain {
        return "same";
    }
    if piece.starts_with('+') && piece[1..] == plain {
        return "a plus sign";
    }
    if piece.contains(',') && piece.replace(',', "") == plain {
        return "a thousands separator";
    }
    if let Ok(p) = piece.trim_start_matches('+').parse::<f64>() {
        if p == n || (p - n).abs() < 1e-9 {
            return "decimal formatting";
        }
        if (p + n).abs() < 1e-9 {
            return "the sign: number negated";
        }
        if (p - n).abs() > 1e-9 {
            return "another value";
        }
    }
    if piece.contains('(') || piece.contains('-') {
        return "a range";
    }
    if !piece.chars().any(|c| c.is_ascii_digit()) {
        return "a word";
    }
    "other"
}

/// Why a line's text is not its template refilled: one cause, the first
/// that holds in this order.
fn cause(l: &Line) -> String {
    let c = cause_of(l);
    if !l.rows.is_empty() || l.text.contains('\n') {
        return format!("several rows: {c}");
    }
    c
}

fn cause_of(l: &Line) -> String {
    let slots_n = l.template.matches('#').count();
    if slots_n == 0 {
        return if l.numbers.is_empty() { "no #: text differs from template".into() } else { "no #: numbers without slots".into() };
    }
    if slots_n != l.numbers.len() {
        return "slots and numbers differ in count".into();
    }
    let Some(pieces) = slots(&l.template, &l.text) else {
        return if l.numbers.iter().any(|n| n.is_none()) {
            "template words not found in text (a number unread)".into()
        } else {
            "template words not found in text".into()
        };
    };
    let kinds: Vec<&str> = pieces.iter().zip(&l.numbers).map(|(p, n)| slot_kind(p, *n)).filter(|k| *k != "same").collect();
    let mut kinds = kinds;
    kinds.sort();
    kinds.dedup();
    if kinds.is_empty() {
        return "rebuilds (no slot differs)".into();
    }
    kinds.join(" + ")
}

/// A refill by a wider rule: each slot by its number as the text's piece
/// shows it (a plus sign kept, decimal places kept), several rows by their
/// rows' templates joined. What it recovers is what a simple exact rule
/// recovers with a formatting byte a slot.
fn wider(l: &Line) -> bool {
    if l.numbers.iter().any(|n| n.is_none()) {
        return false;
    }
    if l.template.matches('#').count() != l.numbers.len() {
        return false;
    }
    let Some(pieces) = slots(&l.template, &l.text) else {
        return false;
    };
    pieces.iter().zip(&l.numbers).all(|(p, n)| {
        let n = n.unwrap_or(f64::NAN);
        let body = p.strip_prefix('+').unwrap_or(p);
        // a formatting byte: plus sign, and the decimals written
        match body.parse::<f64>() {
            Ok(v) => v == n && {
                let dec = body.split_once('.').map_or(0, |(_, d)| d.len());
                format!("{n:.dec$}") == body
            },
            Err(_) => false,
        }
    })
}

// ---- opening ------------------------------------------------------------------------------------

fn opened(dir: &str) -> Result<(std::path::PathBuf, Annotations), Failed> {
    let mock = std::path::Path::new(dir).join("mock");
    let index = Index::load(&mock)?;
    let [account] = index.entries() else {
        return Err(format!("{} does not hold one account", mock.display()).into());
    };
    let uuid = account.uuid.as_deref().ok_or("the account has no uuid")?;
    let intent = match std::fs::symlink_metadata(annotations_path(&mock, uuid)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Annotations::open_memory_for(uuid)?,
        _ => Annotations::open_read_only_for(&mock, uuid)?,
    };
    Ok((account.facts_path(&mock), intent))
}

fn shuffled(n: usize) -> Vec<usize> {
    let mut state = SEED;
    let mut next = || {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    };
    let mut order: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        let j = (next() % (i as u64 + 1)) as usize;
        order.swap(i, j);
    }
    order
}

fn kind_of(h: &Held) -> String {
    let frame = h.item.frame.as_deref().unwrap_or("none");
    let tab = match h.place.kind.as_str() {
        "character" => "character",
        _ => h.place.tab_type.as_deref().unwrap_or("none"),
    };
    format!("{frame}/{tab}")
}

// ---- histograms ---------------------------------------------------------------------------------

#[derive(Default)]
struct Hist(BTreeMap<usize, u64>);

impl Hist {
    fn add(&mut self, n: usize) {
        *self.0.entry(n).or_default() += 1;
    }
    fn json(&self) -> Value {
        let total: u64 = self.0.values().sum();
        let sum: u64 = self.0.iter().map(|(k, v)| *k as u64 * v).sum();
        let mut cum = 0;
        let mut p50 = 0;
        let mut p99 = 0;
        let mut max = 0;
        for (k, v) in &self.0 {
            cum += v;
            if p50 == 0 && cum * 2 >= total {
                p50 = *k;
            }
            if p99 == 0 && cum * 100 >= total * 99 {
                p99 = *k;
            }
            max = *k;
        }
        let small: BTreeMap<String, u64> = self.0.iter().filter(|(k, _)| **k <= 12).map(|(k, v)| (k.to_string(), *v)).collect();
        let over: u64 = self.0.iter().filter(|(k, _)| **k > 12).map(|(_, v)| *v).sum();
        json!({ "n": total, "mean": sum as f64 / total.max(1) as f64, "p50": p50, "p99": p99, "max": max,
                "by": small, "over_12": over })
    }
}

fn bucket(n: u64) -> &'static str {
    match n {
        1 => "1",
        2..=4 => "2-4",
        5..=16 => "5-16",
        17..=64 => "17-64",
        65..=256 => "65-256",
        _ => "257+",
    }
}

// ---- the census ---------------------------------------------------------------------------------

/// The model's bytes (the report states them): a reference is 4 bytes, a
/// number 8, a closed word 1.
fn line_entry(l: &Line) -> u64 {
    12 + 9 * l.numbers.len() as u64
        + l.rows.iter().map(|r| 5 + 9 * r.numbers.len() as u64).sum::<u64>()
        + 4 * l.flags_unknown.len() as u64
}

fn property_entry(p: &Property) -> u64 {
    8 + 4 * p.values.len() as u64 + 5 * p.pieces.len() as u64
}

#[derive(Default)]
struct Census {
    t: BTreeMap<&'static str, Table>,
    h: BTreeMap<&'static str, Hist>,
    c: BTreeMap<String, u64>,
    causes: BTreeMap<String, (u64, String)>,
}

impl Census {
    fn t(&mut self, name: &'static str) -> &mut Table {
        self.t.entry(name).or_default()
    }
    fn text(&mut self, name: &'static str, s: &str) -> bool {
        self.t(name).text(s)
    }
    fn otext(&mut self, name: &'static str, s: &Option<String>) {
        if let Some(s) = s {
            self.text(name, s);
        }
    }
    fn count(&mut self, k: impl Into<String>) {
        *self.c.entry(k.into()).or_default() += 1;
    }
    fn hist(&mut self, name: &'static str, n: usize) {
        self.h.entry(name).or_default().add(n);
    }

    /// A string the normalised form's pool holds, met where a new entry or
    /// an item record names it.
    fn pool(&mut self, s: &str) {
        let t = self.t("model: string pool");
        t.text_bytes += s.len() as u64;
        let mut e = Enc::default();
        e.s(s);
        t.add(e.key(), || s.len() as u64 + 4);
    }

    fn line(&mut self, l: &Line) {
        let mut e = Enc::default();
        line_enc(&mut e, l);
        let key = e.key();
        let new = self.t("line: whole").add(key, || line_entry(l));
        let rebuilt = restated(l);
        if new {
            self.pool(&l.template.clone());
            for r in &l.rows {
                self.pool(&r.template.clone());
            }
            for f in &l.flags_unknown {
                self.pool(&f.clone());
            }
            // the text: kept where the rule does not rebuild it
            let t = self.t("model: line text kept (exact rule)");
            t.text_bytes += l.text.len() as u64;
            let mut te = Enc::default();
            te.s(&l.text);
            if !rebuilt {
                t.add(te.key(), || l.text.len() as u64 + 4);
            }
            let t = self.t("model: line text kept (wider rule)");
            if !rebuilt && !wider(l) {
                t.add(te.key(), || l.text.len() as u64 + 4);
            }
            let t = self.t("model: line text kept (always)");
            t.add(te.key(), || l.text.len() as u64 + 4);
        }
        let mut e = Enc::default();
        e.s(&l.source).strs(&l.flags).b(l.flags_unread).strs(&l.flags_unknown).s(&l.template);
        self.t("line: without text and numbers").add(e.key(), || 0);
        // the normalised line: its text dropped where the wider rule
        // rebuilds it, a formatting byte a slot in its place
        let mut e = Enc::default();
        e.s(&l.source).strs(&l.flags).b(l.flags_unread).strs(&l.flags_unknown).s(&l.template).nums(&l.numbers);
        for r in &l.rows {
            e.s(&r.template).nums(&r.numbers);
        }
        if rebuilt || wider(l) {
            let mut fmt = Enc::default();
            fmt.s(&l.template);
            if let Some(pieces) = slots(&l.template, &l.text) {
                for p in pieces {
                    let body = p.strip_prefix('+').unwrap_or(p);
                    e.b(p.starts_with('+')).u(body.split_once('.').map_or(0, |(_, d)| d.len()));
                    fmt.b(p.starts_with('+')).u(body.split_once('.').map_or(0, |(_, d)| d.len()));
                }
            }
            let mut tk = Enc::default();
            tk.s(&l.template);
            self.t("format: templates of rebuilt lines").add(tk.key(), || 0);
            self.t("format: template with its slots' formats").add(fmt.key(), || 0);
        } else {
            e.s(&l.text);
        }
        self.t("line: normalised").add(e.key(), || line_entry(l));
        self.text("line: text", &l.text);
        self.text("line: template", &l.template);
        for r in &l.rows {
            self.text("row: template", &r.template);
        }
        let mut fe = Enc::default();
        fe.strs(&l.flags);
        self.t("line: flags list").add(fe.key(), || 0);
        self.text("line: source", &l.source);
        self.hist("numbers per line", l.numbers.len());
        self.hist("rows per line", l.rows.len());
        for n in l.numbers.iter().chain(l.rows.iter().flat_map(|r| r.numbers.iter())) {
            match n {
                None => self.count("numbers: none"),
                Some(n) if n.fract() == 0.0 && *n >= i32::MIN as f64 && *n <= i32::MAX as f64 => self.count("numbers: integer in i32"),
                Some(n) if n.fract() == 0.0 => self.count("numbers: integer beyond i32"),
                Some(n) if (n * 100.0).fract() == 0.0 => self.count("numbers: two decimals or fewer"),
                Some(_) => self.count("numbers: other fraction"),
            }
        }
        self.count("lines");
        if rebuilt {
            self.count("lines: rebuilt by the exact rule");
        } else {
            if wider(l) {
                self.count("lines: rebuilt by the wider rule alone");
            }
            let c = cause(l);
            let e = self.causes.entry(c).or_insert((0, String::new()));
            e.0 += 1;
            if e.1.is_empty() {
                // the template alone: game text, never an item's number
                e.1 = l.template.clone();
            }
        }
    }

    fn property(&mut self, table: &'static str, p: &Property) -> u128 {
        let mut e = Enc::default();
        property_enc(&mut e, p);
        let key = e.key();
        let new = self.t(table).add(key, || property_entry(p));
        if new {
            self.pool(&p.name.clone());
            for v in &p.values {
                self.pool(&v.clone());
            }
            for piece in &p.pieces {
                match piece.value {
                    Some(v) if p.values.get(v) == Some(&piece.text) => {}
                    Some(_) => {
                        self.count("pieces: a value's piece not its value");
                        self.pool(&piece.text.clone());
                    }
                    None => self.pool(&piece.text.clone()),
                }
            }
        }
        let joined: String = p.pieces.iter().map(|x| x.text.as_str()).collect();
        if joined != p.text {
            self.count("properties: text not its pieces joined");
        }
        self.text("property: name", &p.name);
        for v in &p.values {
            self.text("property: value", v);
        }
        for piece in &p.pieces {
            self.text("property: Piece.text", &piece.text);
        }
        self.text("property: text", &p.text);
        key
    }

    fn named(&mut self, id: &'static str, name: &'static str, n: &Option<Named>) {
        if let Some(Named { id: i, name: nm }) = n {
            self.text(id, i);
            self.otext(name, nm);
        }
    }

    fn held(&mut self, h: &Held) {
        let i = &h.item;
        let unique = i.rarity.as_deref().is_some_and(|r| r.eq_ignore_ascii_case("unique"));
        self.otext(if unique { "ns: name (unique)" } else { "ns: name (other)" }, &i.name);
        self.otext("ns: typeline", &i.typeline);
        self.otext("ns: base", &i.base);
        self.otext("ns: icon", &i.icon);
        self.otext("ns: note", &i.note);
        self.otext("ns: rarity", &i.rarity);
        self.otext("ns: frame", &i.frame);
        for (k, v) in &i.texts {
            self.text("texts: key", k);
            self.text("texts: value", v);
        }
        for s in [&i.name, &i.typeline, &i.base, &i.icon, &i.note].into_iter().flatten() {
            self.pool(&s.clone());
        }
        // the texts map whole
        let mut e = Enc::default();
        e.u(i.texts.len());
        for (k, v) in &i.texts {
            e.s(k).s(v);
        }
        if self.t("item: texts map").add(e.key(), || 1 + 8 * i.texts.len() as u64) {
            let kv: Vec<String> = i.texts.iter().flat_map(|(k, v)| [k.clone(), v.clone()]).collect();
            kv.iter().for_each(|s| self.pool(s));
        }
        let mut e = Enc::default();
        e.strs(&i.flags);
        if self.t("item: flags list").add(e.key(), || 1 + 4 * i.flags.len() as u64) {
            i.flags.clone().iter().for_each(|s| self.pool(s));
        }
        let mut e = Enc::default();
        match &i.sockets {
            None => {
                e.b(false);
            }
            Some(s) => {
                e.b(true).u(s.len());
                for s in s {
                    e.oi(s.group).os(&s.colour).b(s.colour_unread).os(&s.kind);
                }
            }
        }
        let ns = i.sockets.as_ref().map_or(0, |s| s.len()) as u64;
        self.t("item: sockets list").add(e.key(), || 1 + 3 * ns);
        let mut e = Enc::default();
        e.u(i.unread.len());
        i.unread.iter().for_each(|u| unread_enc(&mut e, u));
        if self.t("item: unread list").add(e.key(), || 1 + 12 * i.unread.len() as u64) {
            let words: Vec<String> = i.unread.iter().flat_map(|u| [u.problem.clone()].into_iter().chain(u.name.clone())).collect();
            words.iter().for_each(|s| self.pool(s));
        }
        if !i.unread.is_empty() {
            self.count("items with any unread");
            for u in &i.unread {
                let word = match &u.part {
                    Part::Field(_) => "field",
                    Part::Properties(_) => "properties",
                    Part::Lines(_) => "lines",
                    Part::Flags(_) => "flags",
                    Part::Numbers(_) => "numbers",
                    Part::Class(_) => "class",
                    Part::Price(_) => "price",
                    Part::Site(_) => "site",
                    _ => "other",
                };
                self.count(format!("unread part: {word}"));
            }
        }
        self.hist("unread per item", i.unread.len());

        // lines and properties
        self.hist("lines per item", i.lines.len());
        self.hist("properties per item", i.properties.len());
        self.hist("requirements per item", i.requirements.len());
        for l in &i.lines {
            self.line(l);
        }
        for p in &i.properties {
            self.property("property: whole (properties)", p);
        }
        let mut reqs = Enc::default();
        for p in &i.requirements {
            let k = self.property("property: whole (requirements)", p);
            reqs.0.extend(k.to_le_bytes());
        }
        let nr = i.requirements.len() as u64;
        self.t("item: requirements list").add(reqs.key(), || 1 + 4 * nr);
        self.otext("item: requires", &i.requires);

        // the place and the location's facts
        let p = &h.place;
        let Place { realm, league, kind, id, name, tab_type, parent, container, socketed_in, .. } = p;
        self.text("place: realm", realm);
        self.otext("place: league", league);
        self.text("place: kind", kind);
        self.text("place: id", id);
        self.otext("place: name", name);
        self.otext("place: tab_type", tab_type);
        self.named("place: parent.id", "place: parent.name", parent);
        self.otext("place: container", container);
        self.named("place: socketed_in.id", "place: socketed_in.name", socketed_in);
        let f = &i.facts;
        self.text("facts: realm", &f.realm);
        self.otext("facts: league", &f.league);
        self.text("facts: location_kind", &f.location_kind);
        self.text("facts: location_id", &f.location_id);
        self.otext("facts: container", &f.container);
        self.otext("facts: socketed_in", &f.socketed_in);
        // a place whole (cell and fetch excluded: the item's and the tab's)
        let mut e = Enc::default();
        e.s(realm).os(league).s(kind).s(id).os(name).os(tab_type).os(&parent.as_ref().map(|n| format!("{}\u{0}{:?}", n.id, n.name)))
            .os(container).os(&socketed_in.as_ref().map(|n| format!("{}\u{0}{:?}", n.id, n.name)));
        if self.t("place: whole").add(e.key(), || 24) {
            let ss: Vec<String> = [Some(realm.clone()), league.clone(), Some(kind.clone()), Some(id.clone()), name.clone(), tab_type.clone(), container.clone()]
                .into_iter()
                .flatten()
                .chain(parent.iter().flat_map(|n| [Some(n.id.clone()), n.name.clone()]).flatten())
                .chain(socketed_in.iter().flat_map(|n| [Some(n.id.clone()), n.name.clone()]).flatten())
                .collect();
            ss.iter().for_each(|s| self.pool(s));
        }

        // class, category, price, site
        match &h.class {
            Classed::Is(n) => {
                self.text("ns: class word", n);
            }
            Classed::All(ns) | Classed::FrameUnread { candidates: ns } | Classed::Among { candidates: ns, .. } | Classed::BestiaryUnread { candidates: ns, .. } => {
                ns.iter().for_each(|n| {
                    self.text("ns: class word", n);
                });
            }
            _ => {}
        }
        let d = format!("{:?}", h.class);
        self.text("derived: Classed whole", &d);
        let d = format!("{:?}", h.category);
        self.text("derived: Category whole", &d);
        let d = format!("{:?}", h.price);
        self.text("derived: Priced whole", &d);
        let d = format!("{:?}", h.site);
        self.text("derived: Sited whole", &d);
        self.count(match &h.price {
            Priced::Is(_) => "priced: is",
            Priced::None { .. } => "priced: none",
            Priced::Open(_) => "priced: open",
        });
        let id = &f.id;
        self.count(if id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()) {
            "facts.id: 64 hex"
        } else {
            "facts.id: other"
        });
        self.hist("facts.id length", id.len());
        self.count(if f.removed_at.is_some() { "facts: removed_at some" } else { "facts: removed_at none" });
        if i.cell.is_some() {
            self.count("item: cell some");
        }
        if f.socketed_in.is_some() {
            self.count("item: socketed in another");
        }
        if i.stack.is_some() {
            self.count("item: stack some");
        }
    }

    fn checkpoint(&mut self, n: usize) {
        for t in self.t.values_mut() {
            t.at.push((n, t.seen.len(), t.entry_bytes));
        }
    }
}

fn census(corpus: &Corpus) {
    let items = corpus.items();
    let mut c = Census::default();
    let mut at: Vec<usize> = SEEN.iter().copied().filter(|&s| s < items.len()).collect();
    at.push(items.len());
    for (k, idx) in shuffled(items.len()).into_iter().enumerate() {
        c.held(&items[idx]);
        if at.contains(&(k + 1)) {
            c.checkpoint(k + 1);
        }
    }
    out(json!({ "census": "items", "items": items.len(), "seed": SEED }));
    for (name, t) in &c.t {
        out(json!({ "census": "table", "table": name, "of": t.json() }));
    }
    for (name, h) in &c.h {
        out(json!({ "census": "hist", "of": name, "hist": h.json() }));
    }
    out(json!({ "census": "counts", "counts": c.c }));
    for (cause, (n, ex)) in &c.causes {
        out(json!({ "census": "cause", "cause": cause, "lines": n, "template": ex }));
    }

    // bodies shared, by kind; locations
    let bodies: Vec<(u128, u128)> = items.iter().map(|h| (body_enc(h, true), body_enc(h, false))).collect();
    let mut with: HashMap<u128, u32> = HashMap::new();
    let mut without: HashMap<u128, u32> = HashMap::new();
    for (a, b) in &bodies {
        *with.entry(*a).or_default() += 1;
        *without.entry(*b).or_default() += 1;
    }
    let mut kinds: BTreeMap<String, (u64, u64, u64)> = BTreeMap::new();
    for (h, (a, b)) in items.iter().zip(&bodies) {
        let k = kinds.entry(kind_of(h)).or_default();
        k.0 += 1;
        k.1 += (with[a] > 1) as u64;
        k.2 += (without[b] > 1) as u64;
    }
    let all = kinds.values().fold((0, 0, 0), |s, k| (s.0 + k.0, s.1 + k.1, s.2 + k.2));
    out(json!({ "census": "bodies", "items": all.0, "distinct": with.len(), "distinct_without_note": without.len(),
                "items_shared": all.1, "items_shared_without_note": all.2 }));
    for (kind, (n, a, b)) in kinds {
        out(json!({ "census": "bodies by kind", "kind": kind, "items": n, "shared": a, "shared_without_note": b,
                    "share": a as f64 / n as f64, "share_without_note": b as f64 / n as f64 }));
    }
    let mut per: HashMap<(&str, &str, Option<&str>), u64> = HashMap::new();
    for h in items {
        *per.entry((&h.place.kind, &h.place.id, h.place.league.as_deref())).or_default() += 1;
    }
    let mut buckets: BTreeMap<&str, (u64, u64)> = BTreeMap::new();
    for n in per.values() {
        let b = buckets.entry(bucket(*n)).or_default();
        b.0 += 1;
        b.1 += n;
    }
    out(json!({ "census": "locations", "locations": per.len(),
                "by_items": buckets.iter().map(|(k, (l, i))| (k.to_string(), json!({"locations": l, "items": i}))).collect::<BTreeMap<_, _>>() }));
}

fn explore(corpus: &Corpus) {
    let mut shown: BTreeMap<String, u32> = BTreeMap::new();
    for h in corpus.items() {
        for l in &h.item.lines {
            if restated(l) {
                continue;
            }
            let c = cause(l);
            let n = shown.entry(c.clone()).or_default();
            if *n < 4 {
                out(json!({ "cause": c, "template": l.template, "text": l.text, "numbers": l.numbers,
                            "rows": l.rows.iter().map(|r| json!([r.template, r.numbers])).collect::<Vec<_>>() }));
            }
            *n += 1;
        }
    }
}

fn main() -> Result<(), Failed> {
    let mut args = std::env::args().skip(1);
    let (Some(mode), Some(dir)) = (args.next(), args.next()) else {
        return Err("usage: spike-census <census|explore> <store-dir>".into());
    };
    let (path, intent) = opened(&dir)?;
    let store = Store::open_read_only(&path)?;
    let realm = Realm::parse("pc")?;
    let mut split = Split::default();
    let corpus = Corpus::load_split(&store, &intent, Some(&realm), Membership::Live, &mut split)?;
    eprintln!("loaded {} items, {} locations derived", corpus.items().len(), split.locations_derived);
    match mode.as_str() {
        "census" => census(&corpus),
        "explore" => explore(&corpus),
        _ => return Err("mode: census or explore".into()),
    }
    Ok(())
}
