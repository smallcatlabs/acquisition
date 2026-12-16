//! The parser: a query's text to its tree (C91, C104), over the whole
//! language — composition, strings, item-level terms, member groups,
//! slots and values; `--describe` prints it as this build knows it.
//!
//! What it knows and what it leaves. It knows the grammar, the words the
//! grammar keeps (`and or not`, the calls, `has: is: pseudo. realm:`, the
//! slot words) and what a quoted template says about its own numbers. It
//! knows no field, class, flag or computed value by name: `field op value`
//! is a shape here, and the binder decides whether the field exists — so
//! validity never depends on a corpus, and `mod(` is an ordinary unknown
//! call. It asks the binder one thing, whether a field takes a text
//! (`bind::is_text_field`), since a number typed for one is the text
//! that was typed.
//!
//! Shorthand lowers at once and a tree never holds it: `"T">=90` is
//! `line("T" arg1>=90)`, `line(P).avg>=20` is `line(P avg>=20)`,
//! `sum("T")` is `sum(line("T").arg1)`. A comparison that names no slot is
//! decided by the template's own `#`s **before** it lowers (C92): one is
//! `arg1`, several is the error that lists them, none is an error.
//!
//! A quoted string with a `#` in it is a template, never a phrase: alone it
//! is `line("T")`, the item carries the line (and `-"T"`, it does not).
//! In a quoted template a `+` before a `#` is spelling, as the game and the
//! trade site write a line, and is dropped — the sign is the number's
//! (C90); a `-` there is an error that offers the comparison.
//!
//! There are no silent modes: a bare word, `a b or c` unparenthesised, a
//! template typed with its numbers, and slot words outside their group are
//! each an error that shows its readings, and every reading is a text this
//! parser accepts.
//!
//! Whitespace is and at the level you are in, and never binds across
//! levels. Inside quotes `\"`, `\\` and `\n` are the only escapes; `\n` is
//! the row break of a mod displayed over several rows (`derive.rs`). In a
//! quoted template a dash after a `#` or a `)` is a range dash, `(#-#)`,
//! never a sign, and `#%` needs nothing: the `%` is the template's. Names
//! are words of letters, digits and underscores; a hyphen is never part of
//! a name, so `-` only ever means not, or a minus sign. Quotes are the
//! deliberate signal for text: an adapter may offer a plain text box that
//! wraps its input in `text:` — the query itself never does.
//!
//! # The owner's words (verbatim but for spelling)
//!
//! - Names: "for named pseudo-mods, let's use underscored, because dashes
//!   have meaning elsewhere." With it, the language is shown to be formally
//!   constructible: a parser and printer with a round-trip test (C104) is
//!   the first thing built.
//! - Bare words: "I approve your proposed rule on bare words." It is C91's
//!   own rule, and it passes the break-later test in the right direction —
//!   allowing bare words later breaks nothing, forbidding them later would.
//! - The trade site's spelling of a line: "The trade site accepts "+# ...",
//!   "#% ...", and "+#% ...", so our grammar should accept those because
//!   agents and humans will expect it." On a template alone meaning the
//!   line: "users may want to search for the presence of the line without a
//!   value constraint", and on its negation: "critical for some builds.
//!   allow." No displayed string on the census's store copy holds a `#` (0
//!   of 22,721 items), so the phrase reading it replaces could never match.

use crate::error::{ErrorKind, LanguageError};
use crate::print;
use crate::template;
use crate::tree::{
    self, Collection, Member, Node, Number, Op, Probe, Value, ValueRef, Weighed, is_keyword,
    is_slot_word, is_word_char,
};

/// What a term of a sum is, as a refusal says it.
const SUM_TERMS: &str = "a term is a field, pseudo.<name>, a line's sum (\"T\", line( … ).<slot>) or sum( … ), a weight before it where one is written (2*…)";

/// The calls of the language, as an unknown one is answered with.
const CALLS: [&str; 7] = [
    "line",
    "linked",
    "holds",
    "undecided",
    "sum",
    "true",
    "false",
];

/// Parse a query. The empty text is the empty query: every item in scope.
pub fn parse(text: &str) -> Result<Node, LanguageError> {
    let mut p = Parser {
        src: text,
        pos: 0,
        depth: 0,
    };
    let root = match p.sequence(Level::Root)? {
        Some(node) => node,
        None => Node::All(Vec::new()),
    };
    p.skip_ws();
    if !p.at_end() {
        return Err(p.unexpected("the query to end"));
    }
    finish(root)
}

/// Parse a value: what `--sort` and `--sum` take.
pub fn parse_value(text: &str) -> Result<ValueRef, LanguageError> {
    let mut p = Parser {
        src: text,
        pos: 0,
        depth: 0,
    };
    p.skip_ws();
    let value = p.value_ref(ValueContext::Standalone)?;
    p.skip_ws();
    if !p.at_end() {
        return Err(p.unexpected("the value to end"));
    }
    tree::check_value(&value)?;
    Ok(value)
}

/// The tree's own rules, run on the parser's output as on any tree, and a
/// template typed with its numbers answered with its readings
/// ([`typed_readings`]).
fn finish(root: Node) -> Result<Node, LanguageError> {
    match tree::check(&root) {
        Ok(()) => Ok(root),
        Err(e) if e.kind == ErrorKind::TemplateWithNumbers => {
            Err(e.with_readings(typed_readings(&root)))
        }
        Err(e) => Err(e),
    }
}

/// What an operand is read as: a value under the query's number rule; a
/// value for a field that takes a text, named, where a number typed is
/// the text typed; or a `holds` bound, a count by its own rule.
#[derive(Clone, Copy)]
enum Operand<'n> {
    Any,
    Text(&'n str),
    Count,
}

/// A `holds` bound as typed, where it is a count: a whole number, zero or
/// more, that fits the count — `1.000` among them, a fraction of zeros —
/// and none otherwise.
fn count_of(literal: &str) -> Option<u32> {
    let (negative, digits) = match literal.as_bytes().first() {
        Some(b'-') => (true, &literal[1..]),
        Some(b'+') => (false, &literal[1..]),
        _ => (false, literal),
    };
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    if !fraction.bytes().all(|b| b == b'0') {
        return None;
    }
    let n: u32 = whole.parse().ok()?;
    (!negative || n == 0).then_some(n)
}

/// The refusal of a `holds` bound that is no count.
fn not_a_count() -> LanguageError {
    LanguageError::new(
        ErrorKind::HoldsNeedsBound,
        format!(
            "`holds` counts queries: its bound is a whole number from 0 to {}, and `>` and `<` keep the count they ask for within them",
            u32::MAX
        ),
    )
}

#[derive(Clone, Copy, PartialEq)]
enum Level {
    Root,
    /// Inside `( … )`, `undecided( … )`: ends at `)`.
    Paren,
    /// A `holds` argument: ends at `,` or `)`.
    Argument,
}

#[derive(Clone, Copy, PartialEq)]
enum ValueContext {
    /// `--sort`, `--sum`: a quoted template or a group with no slot named
    /// takes its one slot, by the template's own numbers.
    Standalone,
    /// Inside `undecided( … )`: a lone `"…"` or `line( … )` is a term.
    Thing,
}

#[derive(Clone, Copy, PartialEq)]
enum Conn {
    And,
    Or,
}

struct Parser<'a> {
    src: &'a str,
    pos: usize,
    /// How many levels enclose what is being read ([`tree::MAX_DEPTH`]).
    depth: usize,
}

/// One term of an item-level sequence, with what the sequence needs to
/// know about how it was written.
struct Item {
    node: Node,
    start: usize,
    /// The text of a bare `"…"` — a phrase, or a template alone: what slot
    /// words may wrongly follow.
    quoted: Option<String>,
}

impl<'a> Parser<'a> {
    /// Read one level down — what a `(`, a `not`, a `holds(` or an
    /// `undecided(` at `start` encloses — or refuse a query nested past
    /// [`tree::MAX_DEPTH`] before descending: this parser recurses by the
    /// level, and so does every reader of its tree (C109).
    fn nested<T>(
        &mut self,
        start: usize,
        inner: impl FnOnce(&mut Self) -> Result<T, LanguageError>,
    ) -> Result<T, LanguageError> {
        if self.depth == tree::MAX_DEPTH {
            return Err(tree::too_deep().at(start, self.pos));
        }
        self.depth += 1;
        let read = inner(self);
        self.depth -= 1;
        read
    }

    // ---- characters --------------------------------------------------

    fn rest(&self) -> &'a str {
        &self.src[self.pos..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn peek_at(&self, n: usize) -> Option<char> {
        self.rest().chars().nth(n)
    }

    fn at_end(&self) -> bool {
        self.pos >= self.src.len()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(c) {
            self.pos += c.len_utf8();
            true
        } else {
            false
        }
    }

    fn skip_ws(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.bump();
        }
    }

    fn error(&self, kind: ErrorKind, message: impl Into<String>, start: usize) -> LanguageError {
        LanguageError::new(kind, message).at(start, self.pos.max(start))
    }

    fn unexpected(&self, expected: &str) -> LanguageError {
        let found = match self.peek() {
            Some(c) => format!("`{c}`"),
            None => "the end of the text".to_string(),
        };
        LanguageError::new(
            ErrorKind::Unexpected,
            format!("expected {expected}, found {found}"),
        )
        .at(self.pos, self.pos + self.peek().map_or(0, char::len_utf8))
    }

    fn expect(&mut self, c: char, what: &str) -> Result<(), LanguageError> {
        if self.eat(c) {
            Ok(())
        } else {
            Err(self.unexpected(what))
        }
    }

    /// A run of word characters, or nothing.
    fn word(&mut self) -> &'a str {
        let start = self.pos;
        while self.peek().is_some_and(is_word_char) {
            self.bump();
        }
        &self.src[start..self.pos]
    }

    /// A keyword here, followed by something that is not part of a word.
    fn keyword(&mut self, word: &str) -> bool {
        let rest = self.rest();
        let matches = rest.len() >= word.len()
            && rest.is_char_boundary(word.len())
            && rest[..word.len()].eq_ignore_ascii_case(word)
            && !rest[word.len()..].chars().next().is_some_and(is_word_char);
        if matches {
            self.pos += word.len();
        }
        matches
    }

    // ---- strings, numbers, values ------------------------------------

    /// A quoted string; the opening quote is next.
    fn string(&mut self) -> Result<String, LanguageError> {
        let start = self.pos;
        self.bump();
        let mut out = String::new();
        loop {
            match self.bump() {
                None => {
                    return Err(self.error(
                        ErrorKind::UnterminatedString,
                        "a quoted string never closes",
                        start,
                    ));
                }
                Some('"') => return Ok(out),
                Some('\\') => match self.bump() {
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some('n') => out.push('\n'),
                    _ => {
                        return Err(self.error(
                            ErrorKind::BadEscape,
                            "inside quotes the only escapes are \\\" \\\\ and \\n",
                            self.pos.saturating_sub(2),
                        ));
                    }
                },
                Some(c) => out.push(c),
            }
        }
    }

    /// A number, if one is next ([`Parser::number_text`]). One a query
    /// does not read ([`crate::exact::query_reads`]) is refused at its
    /// span, saying the rule, never read as the nearest float; within the
    /// rule a float gives it back unchanged. A `holds` bound is read by
    /// the count's own rule instead ([`count_of`]), and refused in its
    /// words.
    fn number(&mut self, operand: Operand<'_>) -> Result<Option<Number>, LanguageError> {
        let Some((literal, end)) = self.number_text() else {
            return Ok(None);
        };
        let start = self.pos;
        self.pos = end;
        if let Operand::Count = operand {
            return match count_of(literal) {
                Some(n) => Ok(Some(Number::Int(i64::from(n)))),
                None => {
                    let refused = not_a_count();
                    Err(self.error(refused.kind, refused.message, start))
                }
            };
        }
        if !crate::exact::query_reads(literal) {
            let refused = tree::number_refused(literal);
            return Err(self.error(refused.kind, refused.message, start));
        }
        // under the rule an i64 holds every whole literal
        let number = if literal.contains('.') {
            literal.parse().ok().map(Number::from_f64)
        } else {
            literal.parse().ok().map(Number::Int)
        };
        match number {
            Some(number) => Ok(Some(number)),
            None => {
                self.pos = start;
                Ok(None)
            }
        }
    }

    /// A number's literal, if one is next, and where it ends: an optional
    /// sign, digits, an optional fraction — and nothing word-like after
    /// it, or it is a word (`6L`, an id that starts with a digit). Never
    /// takes the `..` of a range.
    fn number_text(&self) -> Option<(&'a str, usize)> {
        let start = self.pos;
        let rest = self.rest();
        let bytes = rest.as_bytes();
        let mut i = 0;
        if matches!(bytes.first(), Some(b'+' | b'-')) {
            i += 1;
        }
        let digits = i;
        while bytes.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        if i == digits {
            return None;
        }
        if bytes.get(i) == Some(&b'.') && bytes.get(i + 1).is_some_and(u8::is_ascii_digit) {
            i += 1;
            while bytes.get(i).is_some_and(u8::is_ascii_digit) {
                i += 1;
            }
        }
        if rest[i..].chars().next().is_some_and(is_word_char) {
            return None;
        }
        Some((&rest[..i], start + i))
    }

    /// The right-hand side of `op`: a quoted string, a number, a range, or
    /// one plain word, read as `operand` says. For a field that takes a
    /// text (`Operand::Text`, its name: the binder's text fields and `id`,
    /// a line's `template`), a number is the text it was typed as, its
    /// spelling kept (`name:1.10` tests `1.10`, `id:0123` the id `0123`),
    /// and an ordering is refused in the field's own words
    /// (`bind::text_takes`), whatever the operand; a range there is a
    /// range.
    fn value(&mut self, op: Op, operand: Operand<'_>) -> Result<Value, LanguageError> {
        let start = self.pos;
        // a field that takes a text, asked with an ordering: the operator
        // is the mistake, judged before any operand is read, as the tree's
        // check judges it
        if op.is_ordering()
            && let Operand::Text(name) = operand
        {
            let end = self
                .rest()
                .find(|c: char| c.is_whitespace() || c == ')' || c == ',')
                .map_or(self.src.len(), |n| start + n);
            return Err(crate::bind::text_takes(name).at(start, end));
        }
        let value = if self.peek() == Some('"') {
            Value::Text(self.string()?)
        } else if let Some((literal, end)) = self.number_text().filter(|(_, end)| {
            matches!(operand, Operand::Text(_)) && !self.src[*end..].starts_with("..")
        }) {
            self.pos = end;
            Value::Text(literal.to_string())
        } else if self.rest().starts_with("..") {
            self.pos += 2;
            match self.number(operand)? {
                Some(to) => Value::Range {
                    from: None,
                    to: Some(to),
                },
                None => return Err(self.unexpected("a number after `..`")),
            }
        } else if let Some(from) = self.number(operand)? {
            if self.rest().starts_with("..") {
                self.pos += 2;
                Value::Range {
                    from: Some(from),
                    to: self.number(operand)?,
                }
            } else {
                Value::Number(from)
            }
        } else {
            let word = self.word();
            if word.is_empty() {
                return Err(
                    self.unexpected("a value: a word, a number, a range or a quoted string")
                );
            }
            if is_keyword(word) {
                return Err(self.error(
                    ErrorKind::Unexpected,
                    format!(
                        "`{word}` is a word of the language; as a value it is quoted: \"{word}\""
                    ),
                    start,
                ));
            }
            Value::Text(word.to_string())
        };
        if !matches!(self.peek(), None | Some(')' | ','))
            && !self.peek().is_some_and(char::is_whitespace)
        {
            let end = self
                .rest()
                .find(|c: char| c.is_whitespace() || c == ')' || c == ',');
            let whole = &self.src[start..end.map_or(self.src.len(), |n| self.pos + n)];
            return Err(self
                .error(
                    ErrorKind::Unexpected,
                    "a value that is more than letters, digits and underscores is quoted",
                    start,
                )
                .with_readings(if whole.starts_with('"') {
                    Vec::new()
                } else {
                    vec![print::quoted_text(whole)]
                }));
        }
        match &value {
            Value::Range { .. } if op != Op::Eq => Err(self.error(
                ErrorKind::RangeNeedsEquals,
                "a range `a..b` takes `=`",
                start,
            )),
            Value::Text(_) if op.is_ordering() => Err(self.error(
                ErrorKind::ComparisonNeedsNumber,
                format!("`{}` compares with a number", op.as_str()),
                start,
            )),
            _ => Ok(value),
        }
    }

    fn op(&mut self) -> Option<Op> {
        for text in [">=", "<=", ">", "<", "=", ":", "~"] {
            if self.rest().starts_with(text) {
                self.pos += text.len();
                return Op::parse(text);
            }
        }
        None
    }

    fn at_op(&self) -> bool {
        matches!(self.peek(), Some('>' | '<' | '=' | ':' | '~'))
    }

    /// A name, possibly dotted; the first word is already read.
    fn dotted(&mut self, start: usize) -> Result<&'a str, LanguageError> {
        while self.peek() == Some('.') && self.peek_at(1).is_some_and(is_word_char) {
            self.bump();
            self.word();
        }
        let name = &self.src[start..self.pos];
        if tree::is_name(name) {
            Ok(name)
        } else {
            Err(self.error(
                ErrorKind::Unexpected,
                format!("`{name}` is not a name: letters, digits and underscores, never starting with a digit"),
                start,
            ))
        }
    }

    // ---- the item level ------------------------------------------------

    fn at_sequence_end(&self, level: Level) -> bool {
        match self.peek() {
            None => true,
            Some(')') => level != Level::Root,
            Some(',') => level == Level::Argument,
            _ => false,
        }
    }

    /// Terms joined by and (whitespace, `and`) or by `or`. `None`: nothing
    /// was there.
    fn sequence(&mut self, level: Level) -> Result<Option<Node>, LanguageError> {
        let start = self.pos;
        let mut items: Vec<Item> = Vec::new();
        let mut conns: Vec<Conn> = Vec::new();
        loop {
            self.skip_ws();
            if self.at_sequence_end(level) {
                break;
            }
            if !items.is_empty() {
                if self.keyword("or") {
                    conns.push(Conn::Or);
                } else {
                    self.keyword("and");
                    conns.push(Conn::And);
                }
                self.skip_ws();
                if self.at_sequence_end(level) {
                    return Err(self.unexpected("a term after the connective"));
                }
            } else if self.keyword("or") || self.keyword("and") {
                return Err(self.error(
                    ErrorKind::Unexpected,
                    "a connective joins two terms: there is none before it",
                    start,
                ));
            }
            items.push(self.item()?);
        }
        self.slot_words_outside(&items, &conns)?;
        let nodes: Vec<Node> = items.into_iter().map(|i| i.node).collect();
        combine(nodes, &conns, Node::All, Node::Any).map_err(|(and_first, or_first)| {
            self.error(
                ErrorKind::MixedAndOr,
                "and beside or needs parentheses: which did you mean?",
                start,
            )
            .with_readings(vec![print::print(&and_first), print::print(&or_first)])
        })
    }

    /// `"T" low>=15 high<=45`: whitespace never binds a condition to an
    /// occurrence, so slot words after a phrase are an error that offers
    /// the group and the projections.
    fn slot_words_outside(&self, items: &[Item], conns: &[Conn]) -> Result<(), LanguageError> {
        let is_slot_test =
            |item: &Item| matches!(&item.node, Node::Test { field, .. } if is_slot_word(field));
        let Some(first) = items.iter().position(is_slot_test) else {
            return Ok(());
        };
        let word = match &items[first].node {
            Node::Test { field, .. } => field.as_str(),
            _ => "",
        };
        let err =
            tree::slot_outside_group(word).at(items[first].start, items[first].start + word.len());
        let after_quoted = first > 0 && conns.get(first - 1) == Some(&Conn::And);
        let Some(template) = after_quoted
            .then(|| items[first - 1].quoted.as_deref())
            .flatten()
        else {
            return Err(err);
        };
        let mut tests = Vec::new();
        for (i, item) in items.iter().enumerate().skip(first) {
            match &item.node {
                Node::Test { field, op, value }
                    if is_slot_word(field) && conns.get(i - 1) == Some(&Conn::And) =>
                {
                    tests.push((field.clone(), *op, value.clone()));
                }
                _ => break,
            }
        }
        let mut members = vec![template_test(template)];
        members.extend(tests.iter().map(|(attr, op, value)| Member::Test {
            attr: attr.clone(),
            op: *op,
            value: value.clone(),
        }));
        let grouped = print::print(&Node::Members {
            of: Collection::Lines,
            where_: Box::new(Member::All(members)),
        });
        let projected: Vec<String> = tests
            .iter()
            .map(|(slot, op, value)| print::shorthand(template, slot, *op, value))
            .collect();
        Err(err.with_readings(vec![grouped, projected.join(" ")]))
    }

    fn item(&mut self) -> Result<Item, LanguageError> {
        let start = self.pos;
        let opens_quoted = self.peek() == Some('"');
        let node = self.term()?;
        let quoted = match &node {
            Node::Test {
                field,
                op: Op::Contains,
                value: Value::Text(phrase),
            } if opens_quoted && field == "text" => Some(phrase.clone()),
            Node::Members {
                of: Collection::Lines,
                where_,
            } if opens_quoted => match where_.as_ref() {
                Member::Test {
                    attr,
                    op: Op::Eq,
                    value: Value::Text(template),
                } if attr == "template" => Some(template.clone()),
                _ => None,
            },
            _ => None,
        };
        Ok(Item {
            node,
            start,
            quoted,
        })
    }

    fn term(&mut self) -> Result<Node, LanguageError> {
        let start = self.pos;
        if self.eat('-') || self.keyword("not") {
            self.skip_ws();
            if self.at_end() {
                return Err(self.unexpected("a term to negate"));
            }
            return Ok(Node::Not(Box::new(self.nested(start, Self::term)?)));
        }
        if self.eat('(') {
            let inner = self.nested(start, |p| p.sequence(Level::Paren))?;
            self.expect(')', "`)`")?;
            return inner
                .ok_or_else(|| self.error(ErrorKind::EmptyGroup, "`()` holds nothing", start));
        }
        if self.peek() == Some('"') {
            return self.phrase_or_shorthand();
        }
        if self.peek().is_some_and(|c| c.is_ascii_digit())
            && let Some((_, end)) = self.number_text()
        {
            self.pos = end;
            return Err(self.error(
                ErrorKind::Unexpected,
                "a number is not a term: compare something with it (ilvl>=84)",
                start,
            ));
        }
        let word = self.word();
        if word.is_empty() {
            return Err(self.unexpected("a term"));
        }
        if self.peek() == Some('(') {
            return self.call(word, start);
        }
        let name = self.dotted(start)?;
        let computed = tree::is_computed(name);
        if !self.at_op() && !computed {
            return Err(self
                .spaced_operator(name, start)
                .unwrap_or_else(|| self.bare_word(name, start, Collection::Lines, false)));
        }
        self.named_test(name, start)
    }

    /// `ilvl >= 84`: whitespace separates terms, so an operator sits against
    /// its name and its value.
    fn spaced_operator(&self, name: &str, start: usize) -> Option<LanguageError> {
        let after = self.rest().trim_start();
        let op = [">=", "<=", ">", "<", "=", ":", "~"]
            .into_iter()
            .find(|op| after.starts_with(op))?;
        Some(self.error(
            ErrorKind::Unexpected,
            format!("whitespace separates terms, so an operator sits against its name and its value: {name}{op}…"),
            start,
        ))
    }

    fn bare_word(&self, word: &str, start: usize, of: Collection, inside: bool) -> LanguageError {
        let template = Member::Test {
            attr: "template".to_string(),
            op: Op::Contains,
            value: Value::Text(word.to_string()),
        };
        let mut readings = Vec::new();
        if !inside {
            // a name first: a Sonnet run of the re-sit took the first
            // reading of `Loreweave` and searched line text for a unique's
            // name (mcp-sonnet calls 18–21, its fault 3)
            readings.push(print::print(&Node::Test {
                field: "name".to_string(),
                op: Op::Contains,
                value: Value::Text(word.to_string()),
            }));
            readings.push(print::print(&phrase(word)));
            readings.push(print::print(&Node::Members {
                of: Collection::Lines,
                where_: Box::new(template),
            }));
        } else if of == Collection::Lines {
            readings.push(print::print_group(of, &template));
        }
        self.error(
            ErrorKind::BareWord,
            format!("`{word}` alone is never guessed: say what it is"),
            start,
        )
        .with_readings(readings)
    }

    /// `name op value`, with the names the grammar keeps.
    fn named_test(&mut self, name: &str, start: usize) -> Result<Node, LanguageError> {
        if name == "realm" {
            return Err(tree::realm_is_scope().at(start, self.pos));
        }
        if tree::is_computed(name) {
            let value = pseudo(name).map_err(|e| e.at(start, self.pos))?;
            return self.comparison(value, start);
        }
        let op = self.op().ok_or_else(|| self.unexpected("an operator"))?;
        if name == "has" || name == "is" {
            if op != Op::Contains {
                return Err(self.error(
                    ErrorKind::Unexpected,
                    format!("`{name}` takes `:` and a name: {name}:corrupted"),
                    start,
                ));
            }
            let at = self.pos;
            let first = self.word();
            if first.is_empty() {
                return Err(self.unexpected("a name"));
            }
            let what = self.dotted(at)?;
            if name == "is" {
                return Ok(Node::Is(what.to_string()));
            }
            return Ok(Node::Has(what.to_string()));
        }
        let field = tree::spelled(name);
        let operand = match crate::bind::is_text_field(&field) {
            true => Operand::Text(field.as_str()),
            false => Operand::Any,
        };
        let value = self.value(op, operand)?;
        Ok(Node::Test { field, op, value })
    }

    /// A computed value and its comparison: `= > >= < <=` and a number or
    /// a range.
    fn comparison(&mut self, value: ValueRef, start: usize) -> Result<Node, LanguageError> {
        let shown = print::print_value(&value);
        let Some(op) = self.op() else {
            return Err(self.error(
                ErrorKind::Unexpected,
                format!("`{shown}` is a value: compare it ({shown}>=…) or ask undecided({shown})"),
                start,
            ));
        };
        if matches!(op, Op::Contains | Op::Match) {
            return Err(self.error(
                ErrorKind::ComparisonNeedsNumber,
                format!("`{shown}` is a number: it takes = > >= < <="),
                start,
            ));
        }
        let at = self.pos;
        let rhs = self.value(op, Operand::Any)?;
        if matches!(rhs, Value::Text(_)) {
            return Err(self.error(
                ErrorKind::ComparisonNeedsNumber,
                format!("`{shown}` compares with a number"),
                at,
            ));
        }
        Ok(Node::Compare { value, op, rhs })
    }

    /// `"a phrase"`, or the shorthand `"T">=90` / `"T".avg>=20`, which
    /// lowers at once into the line's group.
    fn phrase_or_shorthand(&mut self) -> Result<Node, LanguageError> {
        let start = self.pos;
        let text = self.string()?;
        let named_slot = if self.peek() == Some('.') {
            self.bump();
            Some(self.slot_word()?)
        } else {
            None
        };
        if named_slot.is_none() && !self.at_op() {
            if text.contains('#') {
                // A quoted string with a # in it is a template, never a
                // phrase: alone it means the item carries the line.
                let template = template::unsigned(&text).map_err(|e| e.at(start, self.pos))?;
                return Ok(Node::Members {
                    of: Collection::Lines,
                    where_: Box::new(template_test(&template)),
                });
            }
            if text.is_empty() {
                return Err(self.error(
                    ErrorKind::Unexpected,
                    "an empty phrase finds nothing",
                    start,
                ));
            }
            return Ok(phrase(&text));
        }
        let text = template::unsigned(&text).map_err(|e| e.at(start, self.pos))?;
        let slot = match named_slot {
            Some(slot) => slot,
            None => match slotless(&text) {
                Ok(slot) => slot.to_string(),
                // Typed with its numbers and more than one of them: the
                // numbers are the error, and the comparison is left to the
                // author once the template is right.
                Err(_) if text.bytes().any(|b| b.is_ascii_digit()) => {
                    let readings = typed_readings(&Node::Members {
                        of: Collection::Lines,
                        where_: Box::new(template_test(&text)),
                    });
                    return Err(template::check_typed(&text)
                        .err()
                        .unwrap_or_else(|| {
                            LanguageError::new(
                                ErrorKind::TemplateWithNumbers,
                                "a template writes each number as #",
                            )
                        })
                        .with_readings(readings)
                        .at(start, self.pos));
                }
                Err(e) => return Err(e.at(start, self.pos)),
            },
        };
        let Some(op) = self.op() else {
            return Err(self.error(
                ErrorKind::Unexpected,
                format!("`\"…\".{slot}` is a value: compare it (\"…\".{slot}>=…)"),
                start,
            ));
        };
        if matches!(op, Op::Contains | Op::Match) {
            return Err(self.error(
                ErrorKind::ComparisonNeedsNumber,
                "a line's number takes = > >= < <=",
                start,
            ));
        }
        let at = self.pos;
        let value = self.value(op, Operand::Any)?;
        if matches!(value, Value::Text(_)) {
            return Err(self.error(
                ErrorKind::ComparisonNeedsNumber,
                "a line's number compares with a number",
                at,
            ));
        }
        Ok(Node::Members {
            of: Collection::Lines,
            where_: Box::new(Member::All(vec![
                template_test(&text),
                Member::Test {
                    attr: slot,
                    op,
                    value,
                },
            ])),
        })
    }

    fn slot_word(&mut self) -> Result<String, LanguageError> {
        let start = self.pos;
        let word = self.word();
        if is_slot_word(word) {
            Ok(word.to_string())
        } else {
            Err(self.error(
                ErrorKind::SlotUnknown,
                format!("`{word}` is not a slot word: low, high, avg, arg1, arg2 …"),
                start,
            ))
        }
    }

    fn call(&mut self, name: &str, start: usize) -> Result<Node, LanguageError> {
        match name {
            "true" | "false" => {
                self.bump();
                self.expect(')', "`)`: the constants are true() and false()")?;
                Ok(Node::Const(name == "true"))
            }
            "line" | "linked" => {
                let of = if name == "line" {
                    Collection::Lines
                } else {
                    Collection::Links
                };
                let where_ = self.group(of)?;
                if of == Collection::Lines && self.peek() == Some('.') {
                    self.bump();
                    let slot = self.slot_word()?;
                    return self.projected_comparison(where_, slot, start);
                }
                if of == Collection::Lines && self.at_op() {
                    return Err(self.comparison_after_group(where_, start));
                }
                Ok(Node::Members {
                    of,
                    where_: Box::new(where_),
                })
            }
            "holds" => self.nested(start, |p| p.holds(start)),
            "undecided" => {
                self.bump();
                let probe = self.nested(start, Self::probe)?;
                self.skip_ws();
                self.expect(')', "`)`")?;
                Ok(Node::Undecided(probe))
            }
            "sum" => {
                let value = self.sum(1)?;
                self.comparison(value, start)
            }
            other => Err(self.unknown_call(other, start)),
        }
    }

    fn unknown_call(&self, name: &str, start: usize) -> LanguageError {
        let near: Vec<&str> = CALLS
            .iter()
            .copied()
            .filter(|c| distance(c, name) <= 2)
            .collect();
        let offered = if near.is_empty() {
            CALLS.to_vec()
        } else {
            near
        };
        LanguageError::new(
            ErrorKind::UnknownCall,
            format!("`{name}(` is no call of the language"),
        )
        .with_readings(offered.iter().map(|c| format!("{c}(")).collect())
        .at(start, self.pos)
    }

    /// `line("T")>=15`: the group is the line, and a comparison names
    /// one of its numbers — after the group, `line("T").low>=15`, or inside
    /// it, `line("T" low>=15)`. One pair of readings for each slot word the
    /// group's one quoted template takes — `low`, `high`, `avg` on a ranged
    /// line, `avg` and `arg<N>` on one of two numbers, `arg<N>` otherwise —
    /// and for `arg1` where it names no template; each a query that binds.
    fn comparison_after_group(&mut self, where_: Member, start: usize) -> LanguageError {
        let at = self.pos;
        let message = "a comparison on `line( … )` names one of the line's numbers: after the group, line( … ).<slot>>=…, or inside it, line( … <slot>>=…)";
        let parsed = self
            .op()
            .filter(|op| !matches!(op, Op::Contains | Op::Match))
            .and_then(|op| self.value(op, Operand::Any).ok().map(|rhs| (op, rhs)));
        let Some((op, rhs)) = parsed else {
            self.pos = at;
            return self.error(ErrorKind::SlotMissing, message, start);
        };
        // a reading is a query that binds (rule 5): a text compares with
        // no number, and a template with no number takes no slot
        if matches!(rhs, Value::Text(_)) {
            return self.error(
                ErrorKind::ComparisonNeedsNumber,
                "a line's number compares with a number",
                start,
            );
        }
        let slots: Vec<String> = match sole_template(&where_) {
            Some(template) => {
                let slots = template::slots(template);
                if slots.count == 0 {
                    return template::default_slot(template)
                        .err()
                        .unwrap_or_else(|| LanguageError::new(ErrorKind::SlotMissing, message))
                        .at(start, self.pos);
                }
                let mut words: Vec<String> = Vec::new();
                if let Some((low, high)) = slots.ranged {
                    words.extend(["low", "high", "avg"].map(String::from));
                    words.extend(
                        (1..=slots.count)
                            .filter(|n| *n != low && *n != high)
                            .map(|n| format!("arg{n}")),
                    );
                } else {
                    if slots.mean.is_some() {
                        words.push("avg".to_string());
                    }
                    words.extend((1..=slots.count).map(|n| format!("arg{n}")));
                }
                words
            }
            None => vec!["arg1".to_string()],
        };
        let mut readings = Vec::new();
        for slot in slots {
            readings.push(print::print(&Node::Compare {
                value: ValueRef::Projection {
                    lines: Box::new(where_.clone()),
                    slot: slot.clone(),
                },
                op,
                rhs: rhs.clone(),
            }));
            let test = Member::Test {
                attr: slot,
                op,
                value: rhs.clone(),
            };
            let inside = match &where_ {
                Member::All(members) => {
                    let mut members = members.clone();
                    members.push(test);
                    Member::All(members)
                }
                single => Member::All(vec![single.clone(), test]),
            };
            readings.push(print::print(&Node::Members {
                of: Collection::Lines,
                where_: Box::new(inside),
            }));
        }
        self.error(ErrorKind::SlotMissing, message, start)
            .with_readings(readings)
    }

    /// `line(P).slot op value` lowers to `line(P slot op value)`: a
    /// comparison on a projection means what it means inside the group.
    fn projected_comparison(
        &mut self,
        where_: Member,
        slot: String,
        start: usize,
    ) -> Result<Node, LanguageError> {
        let Some(op) = self.op() else {
            return Err(self.error(
                ErrorKind::Unexpected,
                format!("`line(…).{slot}` is a value: compare it (line(…).{slot}>=…)"),
                start,
            ));
        };
        if matches!(op, Op::Contains | Op::Match) {
            return Err(self.error(
                ErrorKind::ComparisonNeedsNumber,
                "a line's number takes = > >= < <=",
                start,
            ));
        }
        let at = self.pos;
        let value = self.value(op, Operand::Any)?;
        if matches!(value, Value::Text(_)) {
            return Err(self.error(
                ErrorKind::ComparisonNeedsNumber,
                "a line's number compares with a number",
                at,
            ));
        }
        let test = Member::Test {
            attr: slot,
            op,
            value,
        };
        let where_ = match where_ {
            Member::All(mut members) => {
                members.push(test);
                Member::All(members)
            }
            single => Member::All(vec![single, test]),
        };
        Ok(Node::Members {
            of: Collection::Lines,
            where_: Box::new(where_),
        })
    }

    fn holds(&mut self, start: usize) -> Result<Node, LanguageError> {
        self.bump();
        let mut of = Vec::new();
        loop {
            let at = self.pos;
            match self.sequence(Level::Argument)? {
                Some(node) => of.push(node),
                None => {
                    return Err(self.error(
                        ErrorKind::EmptyGroup,
                        "`holds` counts queries: one is missing here",
                        at,
                    ));
                }
            }
            if !self.eat(',') {
                break;
            }
        }
        self.expect(')', "`,` or `)`")?;
        let missing = || {
            LanguageError::new(
                ErrorKind::HoldsNeedsBound,
                "`holds( … )` needs how many: holds(…)>=2, holds(…)=1, holds(…)=2..3",
            )
        };
        let Some(op) = self.op() else {
            return Err(missing().at(start, self.pos));
        };
        let at = self.pos;
        let bound = self.value(op, Operand::Count)?;
        let whole = |n: Number| match n {
            Number::Int(i) => u32::try_from(i).ok(),
            Number::Float(_) => None,
        };
        let not_a_count = || not_a_count().at(at, self.pos);
        let (min, max) = match (op, bound) {
            (Op::Eq, Value::Range { from, to }) => (
                from.map(|n| whole(n).ok_or_else(not_a_count)).transpose()?,
                to.map(|n| whole(n).ok_or_else(not_a_count)).transpose()?,
            ),
            (op, Value::Number(n)) => {
                let n = whole(n).ok_or_else(not_a_count)?;
                match op {
                    Op::Eq => (Some(n), Some(n)),
                    Op::Ge => (Some(n), None),
                    Op::Le => (None, Some(n)),
                    Op::Gt => (Some(n.checked_add(1).ok_or_else(not_a_count)?), None),
                    Op::Lt => (None, Some(n.checked_sub(1).ok_or_else(not_a_count)?)),
                    Op::Contains | Op::Match => return Err(missing().at(start, self.pos)),
                }
            }
            _ => return Err(missing().at(start, self.pos)),
        };
        Ok(Node::Holds { of, min, max })
    }

    /// Inside `undecided( … )`: a thing, when what is there is a value and
    /// nothing more; otherwise a term.
    fn probe(&mut self) -> Result<Probe, LanguageError> {
        self.skip_ws();
        let start = self.pos;
        if let Ok(value) = self.value_ref(ValueContext::Thing) {
            self.skip_ws();
            if self.peek() == Some(')') {
                return Ok(Probe::Thing(value));
            }
        }
        self.pos = start;
        match self.sequence(Level::Paren)? {
            Some(term) => Ok(Probe::Term(Box::new(term))),
            None => Err(self.error(
                ErrorKind::EmptyGroup,
                "`undecided()` asks about nothing: a thing (undecided(class)) or a term",
                start,
            )),
        }
    }

    // ---- values ----------------------------------------------------------

    fn value_ref(&mut self, context: ValueContext) -> Result<ValueRef, LanguageError> {
        let start = self.pos;
        if self.peek() == Some('"') {
            let text = self.string()?;
            let text = template::unsigned(&text).map_err(|e| e.at(start, self.pos))?;
            let lines = Box::new(template_test(&text));
            return self.projection(lines, Some(&text), context, start);
        }
        let word = self.word();
        if word.is_empty() {
            return Err(self.unexpected("a value"));
        }
        if self.peek() == Some('(') {
            return match word {
                "sum" => self.sum(1),
                "line" => {
                    let where_ = self.group(Collection::Lines)?;
                    let quoted = template::selected(&where_).map(str::to_string);
                    self.projection(Box::new(where_), quoted.as_deref(), context, start)
                }
                other => Err(self.error(
                    ErrorKind::Unexpected,
                    format!("`{other}( … )` has no value: a value is a field, pseudo.<name>, line( … ).<slot> or sum( … )"),
                    start,
                )),
            };
        }
        let name = self.dotted(start)?;
        if name == "realm" {
            return Err(tree::realm_is_scope().at(start, self.pos));
        }
        if tree::is_computed(name) {
            return pseudo(name).map_err(|e| e.at(start, self.pos));
        }
        Ok(ValueRef::Field(tree::spelled(name)))
    }

    /// `… .slot` after a quoted template or a line's group. With no slot
    /// named, a standalone value takes the template's one slot; under
    /// `undecided( … )` it is no value at all, and the caller reads a term.
    fn projection(
        &mut self,
        lines: Box<Member>,
        quoted: Option<&str>,
        context: ValueContext,
        start: usize,
    ) -> Result<ValueRef, LanguageError> {
        if self.peek() == Some('.') {
            self.bump();
            let slot = self.slot_word()?;
            return Ok(ValueRef::Projection { lines, slot });
        }
        if context == ValueContext::Thing {
            return Err(self.error(ErrorKind::Unexpected, "not a value", start));
        }
        let slot = slot_of(quoted).map_err(|e| e.at(start, self.pos))?;
        Ok(ValueRef::Projection { lines, slot })
    }

    /// `sum( … )`, `sum` already read and `(` next (C215): a list of
    /// terms, each an optional weight, `<number>*`, and a value — a line's
    /// sum as one argument has always been written (`"T"`, `"T".slot`,
    /// `line(P).slot`), a computed value, a field, or a sum of several.
    /// `level` counts the sums this one stands in, the first 1. A lone
    /// line with no weight is the line's sum, the tree `sum("T")` has
    /// always given; a lone value of another kind with no weight is held
    /// as written, for [`tree::check`] to refuse with the value itself as
    /// its reading, printed where it stands — compared, or asked by
    /// `undecided( … )`.
    fn sum(&mut self, level: usize) -> Result<ValueRef, LanguageError> {
        self.bump();
        let mut terms: Vec<Weighed> = Vec::new();
        loop {
            self.skip_ws();
            let several = !terms.is_empty();
            terms.push(self.weighed(level, several)?);
            self.skip_ws();
            if self.eat(',') {
                continue;
            }
            self.expect(')', "`,` and another value, or `)`")?;
            break;
        }
        match terms.as_slice() {
            [lone] if !lone.weighed() && !matches!(lone.value, ValueRef::Sum { .. }) => {
                Ok(ValueRef::WeighedSum(terms))
            }
            _ => Ok(tree::sum_of(terms)),
        }
    }

    /// One term of a sum: its weight, where `<number>*` is written, and
    /// its value. `several`: a term has been read before it.
    fn weighed(&mut self, level: usize, several: bool) -> Result<Weighed, LanguageError> {
        let weight = self.weight()?;
        let value = self.term_value(level, several || weight.is_some())?;
        Ok(Weighed {
            weight: weight.unwrap_or(Weighed::ONE),
            value,
        })
    }

    /// A term's weight, where a number is next: one the language takes
    /// (`exact::weight_reads`), signed or not, and `*` after it.
    fn weight(&mut self) -> Result<Option<Number>, LanguageError> {
        let start = self.pos;
        if self.peek() == Some('-') && !self.peek_at(1).is_some_and(|c| c.is_ascii_digit()) {
            let reading = format!(
                "{}-1*{}",
                &self.src[..start],
                self.src[start + 1..].trim_start()
            );
            return Err(self
                .error(
                    ErrorKind::Unexpected,
                    "a term of a sum is a value, and a value taken away is weighed by -1: -1*…",
                    start,
                )
                .with_readings(vec![reading]));
        }
        // the weight's rule, narrower than a number's, says its own bound
        if let Some((literal, end)) = self.number_text()
            && !crate::exact::weight_reads(literal)
        {
            let refused = tree::weight_refused(literal);
            self.pos = end;
            return Err(self.error(refused.kind, refused.message, start));
        }
        let Some(n) = self.number(Operand::Any)? else {
            return Ok(None);
        };
        let end = self.pos;
        self.skip_ws();
        if self.eat('*') {
            self.skip_ws();
            return Ok(Some(n));
        }
        if matches!(self.peek(), None | Some(',' | ')')) {
            return Err(self.error(
                ErrorKind::Unexpected,
                "a number alone is no value of a sum: a weight stands before a value, 2*…",
                start,
            ));
        }
        Err(self
            .error(
                ErrorKind::Unexpected,
                "a weight is joined to its value by `*`: 2*…",
                start,
            )
            .with_readings(vec![format!(
                "{}*{}",
                &self.src[..end],
                &self.src[self.pos..]
            )]))
    }

    /// A term's value. A line's group with no slot named takes its
    /// template's one number, as one-argument `sum` does; in a sum of
    /// several, a template of several numbers offers each.
    fn term_value(&mut self, level: usize, several: bool) -> Result<ValueRef, LanguageError> {
        let start = self.pos;
        let (lines, quoted) = if self.peek() == Some('"') {
            let text = self.string()?;
            let text = template::unsigned(&text).map_err(|e| e.at(start, self.pos))?;
            (template_test(&text), Some(text))
        } else {
            let word = self.word();
            if word.is_empty() {
                return Err(self.unexpected(SUM_TERMS));
            }
            if self.peek() != Some('(') {
                let name = self.dotted(start)?;
                if name == "realm" {
                    return Err(tree::realm_is_scope().at(start, self.pos));
                }
                if tree::is_computed(name) {
                    return pseudo(name).map_err(|e| e.at(start, self.pos));
                }
                return Ok(ValueRef::Field(tree::spelled(name)));
            }
            match word {
                "line" => {
                    let where_ = self.group(Collection::Lines)?;
                    let quoted = template::selected(&where_).map(str::to_string);
                    (where_, quoted)
                }
                "sum" if level > tree::SUM_LEVELS => {
                    return Err(tree::sum_in_sum_in_sum().at(start, self.pos));
                }
                "sum" => return self.sum(level + 1),
                other => {
                    return Err(self.error(
                        ErrorKind::Unexpected,
                        format!("`{other}( … )` is no value of a sum: {SUM_TERMS}"),
                        start,
                    ));
                }
            }
        };
        let slot = if self.peek() == Some('.') {
            self.bump();
            self.slot_word()?
        } else {
            let several = several || self.rest().trim_start().starts_with(',');
            slot_of(quoted.as_deref()).map_err(|e| {
                let e = e.at(start, self.pos);
                match quoted.as_deref() {
                    Some(template) if several => {
                        let (before, after) = self.src.split_at(self.pos);
                        e.with_readings(
                            template::slot_words(template)
                                .iter()
                                .map(|slot| format!("{before}.{slot}{after}"))
                                .collect(),
                        )
                    }
                    _ => e,
                }
            })?
        };
        Ok(ValueRef::Sum {
            lines: Box::new(lines),
            slot,
        })
    }

    // ---- member groups ---------------------------------------------------

    /// `( … )` of a `line` or a `linked`; the `(` is next.
    fn group(&mut self, of: Collection) -> Result<Member, LanguageError> {
        let start = self.pos;
        self.bump();
        let inner = self.member_sequence(of)?;
        self.expect(')', "`)`")?;
        inner.ok_or_else(|| {
            self.error(
                ErrorKind::EmptyGroup,
                format!("`{}()` says nothing about its member", of.call()),
                start,
            )
        })
    }

    fn member_sequence(&mut self, of: Collection) -> Result<Option<Member>, LanguageError> {
        let start = self.pos;
        let mut members = Vec::new();
        let mut conns = Vec::new();
        loop {
            self.skip_ws();
            if matches!(self.peek(), None | Some(')')) {
                break;
            }
            if !members.is_empty() {
                if self.keyword("or") {
                    conns.push(Conn::Or);
                } else {
                    self.keyword("and");
                    conns.push(Conn::And);
                }
                self.skip_ws();
                if matches!(self.peek(), None | Some(')')) {
                    return Err(self.unexpected("a condition after the connective"));
                }
            } else if self.keyword("or") || self.keyword("and") {
                return Err(self.error(
                    ErrorKind::Unexpected,
                    "a connective joins two conditions: there is none before it",
                    start,
                ));
            }
            members.push(self.member_term(of)?);
        }
        combine(members, &conns, Member::All, Member::Any).map_err(|(and_first, or_first)| {
            self.error(
                ErrorKind::MixedAndOr,
                "and beside or needs parentheses: which did you mean?",
                start,
            )
            .with_readings(vec![
                print::print_group(of, &and_first),
                print::print_group(of, &or_first),
            ])
        })
    }

    fn member_term(&mut self, of: Collection) -> Result<Member, LanguageError> {
        let start = self.pos;
        if self.eat('-') || self.keyword("not") {
            self.skip_ws();
            return Ok(Member::Not(Box::new(
                self.nested(start, |p| p.member_term(of))?,
            )));
        }
        if self.eat('(') {
            let inner = self.nested(start, |p| p.member_sequence(of))?;
            self.expect(')', "`)`")?;
            return inner
                .ok_or_else(|| self.error(ErrorKind::EmptyGroup, "`()` holds nothing", start));
        }
        if self.peek() == Some('"') {
            let text = self.string()?;
            if of != Collection::Lines {
                return Err(self.error(
                    ErrorKind::NotInsideGroup,
                    "a quoted template selects a line: a link group has none",
                    start,
                ));
            }
            let text = template::unsigned(&text).map_err(|e| e.at(start, self.pos))?;
            if self.at_op() || self.peek() == Some('.') {
                let slot = slotless(&text).unwrap_or("arg1");
                return Err(self
                    .error(
                        ErrorKind::Unexpected,
                        "inside the group a number is named after the template",
                        start,
                    )
                    .with_readings(vec![format!("{} {slot}>=…", print::quoted_text(&text))]));
            }
            return Ok(template_test(&text));
        }
        let word = self.word();
        if word.is_empty() {
            return Err(self.unexpected("a condition"));
        }
        if self.peek() == Some('(') {
            return match word {
                "true" | "false" => {
                    self.bump();
                    self.expect(')', "`)`: the constants are true() and false()")?;
                    Ok(Member::Const(word == "true"))
                }
                call if CALLS.contains(&call) => Err(self.error(
                    ErrorKind::NotInsideGroup,
                    format!("`{call}( … )` is asked of the item, never inside a member's group"),
                    start,
                )),
                other => Err(self.unknown_call(other, start)),
            };
        }
        let name = self.dotted(start)?;
        if !self.at_op() {
            return Err(self
                .spaced_operator(name, start)
                .unwrap_or_else(|| self.bare_word(name, start, of, true)));
        }
        if name == "has" || name == "realm" || tree::is_computed(name) {
            return Err(self.error(
                ErrorKind::NotInsideGroup,
                format!("`{name}` is asked of the item, never inside a member's group"),
                start,
            ));
        }
        let op = self.op().ok_or_else(|| self.unexpected("an operator"))?;
        if name == "is" {
            if op != Op::Contains {
                return Err(self.error(
                    ErrorKind::Unexpected,
                    "`is` takes `:` and a name: is:fractured",
                    start,
                ));
            }
            let at = self.pos;
            let first = self.word();
            if first.is_empty() {
                return Err(self.unexpected("a name"));
            }
            return Ok(Member::Is(self.dotted(at)?.to_string()));
        }
        let value = match self.value(
            op,
            match name == "template" {
                true => Operand::Text(name),
                false => Operand::Any,
            },
        )? {
            // `template="T"` is the bare "T" spelled out: the same spelling rule.
            Value::Text(template) if name == "template" && op == Op::Eq => {
                Value::Text(template::unsigned(&template).map_err(|e| e.at(start, self.pos))?)
            }
            other => other,
        };
        Ok(Member::Test {
            attr: name.to_string(),
            op,
            value,
        })
    }
}

// ---- helpers -------------------------------------------------------------

fn phrase(text: &str) -> Node {
    Node::Test {
        field: "text".to_string(),
        op: Op::Contains,
        value: Value::Text(text.to_string()),
    }
}

fn template_test(template: &str) -> Member {
    Member::Test {
        attr: "template".to_string(),
        op: Op::Eq,
        value: Value::Text(template.to_string()),
    }
}

/// The one quoted template among a group's conjuncts, when it has exactly
/// one: what a comparison after the group takes its slot words from.
fn sole_template(where_: &Member) -> Option<&str> {
    let mut all = Vec::new();
    template::conjuncts(where_, &mut all);
    let mut quoted = all.into_iter().filter_map(|m| match m {
        Member::Test {
            attr,
            op: Op::Eq,
            value: Value::Text(template),
        } if attr == "template" => Some(template.as_str()),
        _ => None,
    });
    let first = quoted.next()?;
    quoted.next().is_none().then_some(first)
}

/// The slot a slotless comparison means, by the template's own numbers. A
/// template typed with its numbers is judged by the template it stands
/// for, so that the error the author sees is the one about the numbers.
fn slotless(template: &str) -> Result<&'static str, LanguageError> {
    if template.bytes().any(|b| b.is_ascii_digit()) {
        template::default_slot(&template::typed(template).0)
    } else {
        template::default_slot(template)
    }
}

fn slot_of(quoted: Option<&str>) -> Result<String, LanguageError> {
    match quoted {
        Some(template) => slotless(template).map(str::to_string),
        None => Err(LanguageError::new(
            ErrorKind::SlotMissing,
            "name the number: line( … ).arg1, or .low .high .avg on a ranged line, .avg on one of two numbers",
        )),
    }
}

/// `pseudo.<name>` or `pseudo.<name>.<slot>`.
fn pseudo(dotted: &str) -> Result<ValueRef, LanguageError> {
    let mut parts = dotted.split('.').skip(1);
    let bad = || {
        LanguageError::new(
            ErrorKind::Unexpected,
            format!(
                "`{dotted}` is not a computed value: pseudo.<name>, and a ranged one takes a slot word last (pseudo.<name>.avg)"
            ),
        )
    };
    let name = parts.next().ok_or_else(bad)?;
    let slot = parts.next();
    if parts.next().is_some() || slot.is_some_and(|s| !is_slot_word(s)) {
        return Err(bad());
    }
    Ok(ValueRef::Pseudo {
        name: tree::spelled(name),
        slot: slot.map(str::to_string),
    })
}

/// Terms and their connectives into one node; a mix is the error, carried
/// as its two readings — and binding tighter, then or binding tighter.
fn combine<T: Clone>(
    terms: Vec<T>,
    conns: &[Conn],
    all: fn(Vec<T>) -> T,
    any: fn(Vec<T>) -> T,
) -> Result<Option<T>, (T, T)> {
    let group = |mut run: Vec<T>, make: fn(Vec<T>) -> T| match run.len() {
        1 => run.remove(0),
        _ => make(run),
    };
    if terms.is_empty() {
        return Ok(None);
    }
    if conns.iter().all(|c| *c == Conn::And) {
        return Ok(Some(group(terms, all)));
    }
    if conns.iter().all(|c| *c == Conn::Or) {
        return Ok(Some(group(terms, any)));
    }
    let split = |at: Conn, inner: fn(Vec<T>) -> T, outer: fn(Vec<T>) -> T| {
        let mut runs: Vec<Vec<T>> = vec![Vec::new()];
        for (i, term) in terms.iter().enumerate() {
            if i > 0 && conns[i - 1] == at {
                runs.push(Vec::new());
            }
            if let Some(run) = runs.last_mut() {
                run.push(term.clone());
            }
        }
        group(
            runs.into_iter().map(|run| group(run, inner)).collect(),
            outer,
        )
    };
    Err((split(Conn::Or, all, any), split(Conn::And, any, all)))
}

/// Edit distance, for offering a near name.
fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut previous = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cost = if ca == cb { previous } else { previous + 1 };
            previous = row[j + 1];
            row[j + 1] = cost.min(row[j] + 1).min(previous + 1);
        }
    }
    row[b.len()]
}

// ---- the readings of a template typed with its numbers -------------------

/// The readings of a query whose templates are typed with their numbers,
/// the one maker for every caller: any value, each template replaced by
/// the template it stands for; and that value, each number it carried
/// pinned at its own slot — offered only where every such number is one
/// the deriver reads (`template::scan`'s flag), so that every pin is a
/// number a query reads. A reading the tree's own check refuses (a
/// template typed with its numbers that no selector names) is not
/// offered, so no reading is a query the parser refuses.
fn typed_readings(node: &Node) -> Vec<String> {
    [false, true]
        .into_iter()
        .filter_map(|that_value| retyped_node(node, that_value))
        .filter(|reading| tree::check(reading).is_ok())
        .map(|reading| print::print(&reading))
        .collect()
}

/// The tree with every typed template replaced by the template it stands
/// for; with `that_value`, each number it carried becomes an `argN=` beside
/// it, and none where a number is one the deriver does not read.
fn retyped_node(node: &Node, that_value: bool) -> Option<Node> {
    let again = |n: &Node| retyped_node(n, that_value);
    let each = |c: &[Node]| c.iter().map(again).collect::<Option<Vec<Node>>>();
    Some(match node {
        Node::All(c) => Node::All(each(c)?),
        Node::Any(c) => Node::Any(each(c)?),
        Node::Not(inner) => Node::Not(Box::new(again(inner)?)),
        Node::Holds { of, min, max } => Node::Holds {
            of: each(of)?,
            min: *min,
            max: *max,
        },
        Node::Undecided(Probe::Term(term)) => Node::Undecided(Probe::Term(Box::new(again(term)?))),
        Node::Undecided(Probe::Thing(value)) => {
            Node::Undecided(Probe::Thing(retyped_value(value, that_value)?))
        }
        Node::Members {
            of: Collection::Lines,
            where_,
        } => Node::Members {
            of: Collection::Lines,
            where_: Box::new(retyped_group(where_, that_value)?),
        },
        Node::Compare { value, op, rhs } => Node::Compare {
            value: retyped_value(value, that_value)?,
            op: *op,
            rhs: rhs.clone(),
        },
        other => other.clone(),
    })
}

fn retyped_value(value: &ValueRef, that_value: bool) -> Option<ValueRef> {
    Some(match value {
        ValueRef::Sum { lines, slot } => ValueRef::Sum {
            lines: Box::new(retyped_group(lines, that_value)?),
            slot: slot.clone(),
        },
        ValueRef::Projection { lines, slot } => ValueRef::Projection {
            lines: Box::new(retyped_group(lines, that_value)?),
            slot: slot.clone(),
        },
        ValueRef::WeighedSum(terms) => ValueRef::WeighedSum(
            terms
                .iter()
                .map(|term| {
                    Some(Weighed {
                        weight: term.weight,
                        value: retyped_value(&term.value, that_value)?,
                    })
                })
                .collect::<Option<Vec<Weighed>>>()?,
        ),
        other => other.clone(),
    })
}

fn retyped_group(where_: &Member, that_value: bool) -> Option<Member> {
    let Some(quoted) = template::selected(where_) else {
        return Some(where_.clone());
    };
    if !quoted.bytes().any(|b| b.is_ascii_digit()) {
        return Some(where_.clone());
    }
    let (hashed, slots) = template::scan(quoted);
    let mut with = vec![template_test(&hashed)];
    if that_value {
        // each number pinned at its own slot, a `#` the line already had
        // counted and left open
        for (at, slot) in slots.iter().enumerate() {
            match slot {
                None => {}
                Some((_, false)) => return None,
                Some((n, true)) => with.push(Member::Test {
                    attr: format!("arg{}", at + 1),
                    op: Op::Eq,
                    value: Value::Number(Number::from_f64(*n)),
                }),
            }
        }
    }
    Some(selector_replaced(where_, &with))
}

/// The group with its selector replaced by `with`, where the selection
/// rule found it ([`template::selected`], through [`template::conjuncts`]):
/// in every nested and and under a doubled not, its neighbours kept.
fn selector_replaced(member: &Member, with: &[Member]) -> Member {
    let selector = |m: &Member| match m {
        Member::Test {
            attr,
            op: Op::Eq,
            value: Value::Text(_),
        } => attr == "template",
        _ => false,
    };
    match member {
        Member::All(children) => Member::All(
            children
                .iter()
                .flat_map(|c| match selector(c) {
                    true => with.to_vec(),
                    false => vec![selector_replaced(c, with)],
                })
                .collect(),
        ),
        Member::Not(inner) => match inner.as_ref() {
            Member::Not(twice) => Member::Not(Box::new(Member::Not(Box::new(selector_replaced(
                twice, with,
            ))))),
            _ => member.clone(),
        },
        m if selector(m) => match with {
            [one] => one.clone(),
            _ => Member::All(with.to_vec()),
        },
        other => other.clone(),
    }
}
