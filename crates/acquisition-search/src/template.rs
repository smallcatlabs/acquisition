//! What a quoted template says about its own numbers (C90, C92): the
//! words that name a number. A template is the displayed English with each
//! number replaced by `#`, so its slots are a property of the string and
//! every check here needs no corpus: validity never depends on one.
//!
//! # The slot words
//!
//! ```text
//!   arg1 arg2 arg3 …    every number of a template by position, counting from 1 (arg2 is the
//!                       second # of the template), a ranged pair's two numbers included
//!   low  high  avg      on a ranged line: a template with exactly one `# to #`. low and high are
//!                       that pair, avg their mean.
//!   avg                 also on a template of exactly two numbers: their mean, as the trade site
//!                       compares such a line (the owner: "accepted").
//!                         "Adds # to # Cold Damage"                  low=arg1  high=arg2
//!                         "# to # Added Physical Damage per # Armour or Evasion Rating on Shield"
//!                                                                    low=arg1  high=arg2  arg3 the per-N
//!   two `# to #`        not ranged: low, high or avg on it is an error that lists arg1 … arg4
//!   (#-#)               "Bow: Adds (#-#) to (#-#) Cold Damage" describes possible rolls and never
//!                       reads `# to #`: positional only — a line, and searchable, like any other
//! ```
//!
//! # The owner's words (verbatim but for spelling)
//!
//! - Positions are `arg<N>`, his form, after he asked whether `#1` and `#2`
//!   could lose the special character: the template is a format string and
//!   its numbers are the arguments filled into it, so every slot word is a
//!   plain word and `#` means one thing, the placeholder inside a quoted
//!   template.
//! - The ranged line. On the shield line: "average is of the first two
//!   numbers". On `(#-#)`: "real items will only ever have 'Adds # to # Cold
//!   Damager'. The ranges-of-range are the underlying mods that allow the
//!   upper and lower limits to be randomized, but they will not appear in
//!   real items." The two-pair error was proposed at the harvest and agreed
//!   the same day. The census (`item-facts/scripts/ranged-split.py`): 167
//!   templates with one pair alone, 17 with a further number — the pair
//!   first in every one — 2 with two pairs (two lines in the corpus), 423
//!   with several numbers and no pair, 166 `(#-#)`, every one under a slot
//!   prefix in `explicitMods`.

use crate::error::{ErrorKind, LanguageError};
use crate::tree::{Member, Op, Value, arg_index};

/// The group's conjuncts: what must all hold on one occurrence, through
/// every nested and and a doubled not — `"T" (source=explicit arg1>=90)`
/// is `"T" source=explicit arg1>=90`. The one reading of a group's and that
/// the slot check here, the together bound and the selector share, so
/// that parentheses never change which of them applies.
pub(crate) fn conjuncts<'a>(member: &'a Member, out: &mut Vec<&'a Member>) {
    match member {
        Member::All(children) => children.iter().for_each(|c| conjuncts(c, out)),
        Member::Not(inner) => match inner.as_ref() {
            Member::Not(twice) => conjuncts(twice, out),
            _ => out.push(member),
        },
        other => out.push(other),
    }
}

/// The quoted template a line group selects, when exactly one is among
/// its conjuncts. A template inside an or, or under a not, selects no
/// single line and is left to the evaluator.
pub(crate) fn selected(where_: &Member) -> Option<&str> {
    let mut all = Vec::new();
    conjuncts(where_, &mut all);
    let mut found = all.into_iter().filter_map(|member| match member {
        Member::Test {
            attr,
            op: Op::Eq,
            value: Value::Text(t),
        } if attr == "template" => Some(t.as_str()),
        _ => None,
    });
    match (found.next(), found.next()) {
        (Some(t), None) => Some(t),
        _ => None,
    }
}

/// Every template a line group names by `template="…"`, anywhere in it,
/// in its order: what `show.rs`'s whole-table test reads from each
/// translated group.
#[cfg(test)]
pub(crate) fn named(where_: &Member) -> Vec<String> {
    let mut out = Vec::new();
    let mut walk = vec![where_];
    while let Some(member) = walk.pop() {
        match member {
            Member::All(all) | Member::Any(all) => walk.extend(all.iter().rev()),
            Member::Not(inner) => walk.push(inner),
            Member::Test {
                attr,
                op: Op::Eq,
                value: Value::Text(t),
            } if attr == "template" => out.push(t.clone()),
            _ => {}
        }
    }
    out
}

/// How many numbers the template has, which two are its ranged pair — a
/// template with exactly one `# to #` is ranged (the owner) — and
/// which two `avg` is the mean of: the ranged pair, or the template's two
/// numbers where it has exactly two (round x).
pub(crate) struct Slots {
    pub count: usize,
    /// 1-based positions of `low` and `high`.
    pub ranged: Option<(usize, usize)>,
    /// 1-based positions of the two numbers `avg` is the mean of.
    pub mean: Option<(usize, usize)>,
    /// 1-based positions of the low number of each `# to #`, in order.
    pub pairs: Vec<usize>,
}

pub(crate) fn slots(template: &str) -> Slots {
    // numbered by the one scan, so a template still holding a number
    // counts it where it stands
    let (template, numbered) = scan(template);
    let count = numbered.len();
    let mut pairs = Vec::new();
    let mut from = 0;
    while let Some(at) = template[from..].find("# to #") {
        let start = from + at;
        pairs.push(scan(&template[..start]).1.len() + 1);
        // `# to # to #` is two pairs sharing a number: step past one `#`.
        from = start + "# to ".len();
    }
    let ranged = match pairs.as_slice() {
        [low] => Some((*low, *low + 1)),
        _ => None,
    };
    let mean = ranged.or((count == 2).then_some((1, 2)));
    Slots {
        count,
        ranged,
        mean,
        pairs,
    }
}

/// The slot a bound on a display compares (the trade catalogue's
/// `stat.text.bounds`): `avg` where the template's mean pair are both
/// among `open`, the numbers the display leaves to its bound, counted
/// from 1; else its one open number, `arg<N>`, or its first of several;
/// none where it leaves none. The translation reads a site stat's bound
/// by it, and `show` a line's value (`show.rs`), so a stat the form
/// filters and the same line on an item name one value.
pub(crate) fn compared_slot(template: &str, open: &[usize]) -> Option<String> {
    let mean = slots(template)
        .mean
        .filter(|(low, high)| open.contains(low) && open.contains(high));
    match (open, mean) {
        ([], _) => None,
        (_, Some(_)) => Some("avg".to_string()),
        ([first, ..], None) => Some(format!("arg{first}")),
    }
}

/// The pair a bound on a display of two `# to #` or more compares the
/// mean of (the trade catalogue's `stat.text.bounds`): its first, where
/// both its numbers are among `open`; none on any other display. The
/// site compares a pair's mean there (y07: `16 to 22` twice met at 19),
/// and every such text it lists shows one roll twice, so the first is the
/// choice made; a text of no pair compares its first number
/// ([`compared_slot`]; T48).
pub(crate) fn first_pair(template: &str, open: &[usize]) -> Option<(usize, usize)> {
    match slots(template).pairs.as_slice() {
        [low, _, ..] if open.contains(low) && open.contains(&(low + 1)) => Some((*low, low + 1)),
        _ => None,
    }
}

/// The slot words this template takes, as an error lists them.
pub(crate) fn slot_words(template: &str) -> Vec<String> {
    let s = slots(template);
    let mut words: Vec<String> = Vec::new();
    if s.ranged.is_some() {
        words.extend(["low", "high"].map(String::from));
    }
    if s.mean.is_some() {
        words.push("avg".to_string());
    }
    words.extend((1..=s.count).map(|n| format!("arg{n}")));
    words
}

/// The slot a comparison, a sort or a sum means when it names none (C92):
/// one number is `arg1`; several is the error that lists them; none is an
/// error. Decided before the shorthand lowers.
pub(crate) fn default_slot(template: &str) -> Result<&'static str, LanguageError> {
    match slots(template).count {
        1 => Ok("arg1"),
        0 => Err(LanguageError::new(
            ErrorKind::SlotMissing,
            format!("\"{template}\" has no number to compare: a template writes each number as #"),
        )),
        n => Err(LanguageError::new(
            ErrorKind::SlotMissing,
            format!(
                "\"{template}\" has {n} numbers, so say which: {}",
                slot_words(template).join(", ")
            ),
        )),
    }
}

/// A named slot against the template's own numbers.
pub(crate) fn check_slot(template: &str, slot: &str) -> Result<(), LanguageError> {
    let s = slots(template);
    let known = match slot {
        "low" | "high" => s.ranged.is_some(),
        "avg" => s.mean.is_some(),
        other => arg_index(other).is_some_and(|n| n <= s.count),
    };
    if known {
        return Ok(());
    }
    let words = slot_words(template);
    let message = if words.is_empty() {
        format!("\"{template}\" has no number, so `{slot}` names nothing")
    } else if matches!(slot, "low" | "high") {
        format!(
            "`{slot}` is for a ranged line, a template with exactly one `# to #`; \"{template}\" takes: {}",
            words.join(", ")
        )
    } else if slot == "avg" {
        format!(
            "`avg` is for a ranged line, a template with exactly one `# to #`, or a template of exactly two numbers; \"{template}\" takes: {}",
            words.join(", ")
        )
    } else {
        format!("\"{template}\" takes: {}", words.join(", "))
    };
    Err(LanguageError::new(ErrorKind::SlotUnknown, message))
}

/// Where a sign sits directly before a `#`: `+# to maximum Life`, as the
/// game and the trade site write it. A `+` or `-` straight after a `#`, a
/// digit or a `)` is a range dash — `(#-#)` — never a sign.
pub(crate) fn signs(template: &str) -> Vec<(usize, char)> {
    let chars: Vec<(usize, char)> = template.char_indices().collect();
    let mut found = Vec::new();
    for (i, &(at, c)) in chars.iter().enumerate() {
        let before_hash = chars.get(i + 1).is_some_and(|&(_, next)| next == '#');
        let dash = i > 0 && matches!(chars[i - 1].1, '#' | ')' | '0'..='9');
        if (c == '+' || c == '-') && before_hash && !dash {
            found.push((at, c));
        }
    }
    found
}

/// A quoted template as the tree holds it (C90: the sign is carried in the
/// number, so a line's identity has none). A `+` before a `#` is spelling
/// and is dropped — the trade site's `+# to maximum Life` names the line
/// `# to maximum Life`. A `-` there is not spelling: it says the value is
/// negative, which a comparison says, so it is the error that offers one.
pub(crate) fn unsigned(template: &str) -> Result<String, LanguageError> {
    let signs = signs(template);
    let bare: String = template
        .char_indices()
        .filter(|(at, _)| !signs.iter().any(|(s, _)| s == at))
        .map(|(_, c)| c)
        .collect();
    // each slot numbered by the one scan, a number the template still
    // holds counted where it stands
    let negative: Vec<String> = signs
        .iter()
        .filter(|(_, c)| *c == '-')
        .map(|(at, _)| format!("arg{}<0", scan(&template[..*at]).1.len() + 1))
        .collect();
    if negative.is_empty() {
        return Ok(bare);
    }
    // a template that still holds numbers is read as typed with them
    // (`parse::typed_readings`): its template, and those numbers pinned
    // where every one is one the search reads
    let (hashed, numbered) = scan(&bare);
    let quoted = crate::print::quoted_text(&hashed);
    let line = |pins: &[String]| {
        let conditions: Vec<&str> = pins.iter().chain(&negative).map(String::as_str).collect();
        format!("line({quoted} {})", conditions.join(" "))
    };
    let pins: Option<Vec<String>> = numbered
        .iter()
        .enumerate()
        .filter_map(|(at, slot)| slot.map(|(n, read)| (at, n, read)))
        .map(|(at, n, read)| {
            read.then(|| {
                let n = crate::print::number_text(crate::tree::Number::from_f64(n));
                format!("arg{}={n}", at + 1)
            })
        })
        .collect();
    let mut readings = vec![line(&[])];
    if let Some(pins) = pins.filter(|p| !p.is_empty()) {
        readings.push(line(&pins));
    }
    Err(LanguageError::new(
        ErrorKind::SignedTemplate,
        format!("the sign is the number's, never the template's: \"{template}\" is the line {quoted} with a negative value"),
    )
    .with_readings(readings))
}

/// What a tree may hold: a template with no sign before a `#`.
pub(crate) fn check_unsigned(template: &str) -> Result<(), LanguageError> {
    if signs(template).is_empty() {
        return Ok(());
    }
    Err(LanguageError::new(
        ErrorKind::Tree,
        format!("\"{template}\": a tree holds a template without the sign before its #"),
    ))
}

/// A template typed with its numbers (`"+92 to maximum Life"`): no real
/// template carries a digit, so this is the author showing a line as the
/// game displayed it. Its readings are `parse::typed_readings`'s to make,
/// which says when the reading with its numbers pinned is offered.
pub(crate) fn check_typed(template: &str) -> Result<(), LanguageError> {
    if template.bytes().any(|b| b.is_ascii_digit()) {
        let (hashed, _) = typed(template);
        return Err(LanguageError::new(
            ErrorKind::TemplateWithNumbers,
            format!("\"{template}\" is typed with its numbers; its template is \"{hashed}\""),
        ));
    }
    Ok(())
}

/// The template of a displayed string and the numbers taken out of it, in
/// order, the sign carried in the number (C90). A sign straight after a
/// digit or a `#` is a range dash, never a sign: `59-88` is `#-#`. A
/// thousands comma is part of its number: `1,500x` is `#x`.
pub(crate) fn typed(text: &str) -> (String, Vec<f64>) {
    let (template, numbers) = read(text);
    (template, numbers.into_iter().map(|(n, _)| n).collect())
}

/// The same, each number with whether the search reads it as written
/// (`exact::reads`): what the deriver keeps, and what it calls unread.
pub(crate) fn read(text: &str) -> (String, Vec<(f64, bool)>) {
    let (template, slots) = scan(text);
    let numbers = slots.into_iter().flatten().collect();
    (template, numbers)
}

/// The template of a text that may hold both `#` and numbers — the trade
/// site's stat text, `#% chance to gain Phasing for 4 seconds on Kill` —
/// and, for each `#` of it in order, the number that stood there, or none
/// where the text had a `#` (`trade/translate.rs`). One scan with
/// [`read`], so the two never part on what a number is.
pub(crate) fn fixed(text: &str) -> (String, Vec<Option<f64>>) {
    let (template, slots) = scan(text);
    (
        template,
        slots.into_iter().map(|s| s.map(|(n, _)| n)).collect(),
    )
}

/// The one scan: the template, and each `#` of it with the number taken
/// out there and whether the search reads it as written ([`read`]), or
/// none for a `#` the text already had.
pub(crate) fn scan(text: &str) -> (String, Vec<Option<(f64, bool)>>) {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut numbers = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let after_number = out.ends_with('#') || (i > 0 && chars[i - 1].is_ascii_digit());
        let signed = (c == '+' || c == '-')
            && !after_number
            && chars.get(i + 1).is_some_and(char::is_ascii_digit);
        if c.is_ascii_digit() || signed {
            let start = i;
            i += 1;
            while chars.get(i).is_some_and(char::is_ascii_digit) {
                i += 1;
            }
            // `1,500` is one number: a comma, then exactly three digits
            while chars.get(i) == Some(&',')
                && (1..=3).all(|n| chars.get(i + n).is_some_and(char::is_ascii_digit))
                && !chars.get(i + 4).is_some_and(char::is_ascii_digit)
            {
                i += 4;
            }
            if chars.get(i) == Some(&'.') && chars.get(i + 1).is_some_and(char::is_ascii_digit) {
                i += 1;
                while chars.get(i).is_some_and(char::is_ascii_digit) {
                    i += 1;
                }
            }
            let literal: String = chars[start..i].iter().filter(|c| **c != ',').collect();
            numbers.push(Some((
                literal.parse().unwrap_or(0.0),
                crate::exact::reads(&literal),
            )));
            out.push('#');
        } else {
            if c == '#' {
                numbers.push(None);
            }
            out.push(c);
            i += 1;
        }
    }
    (out, numbers)
}
