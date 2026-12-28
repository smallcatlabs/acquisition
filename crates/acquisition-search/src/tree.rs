//! The query tree (C91): one typed value, immutable and serializable, that
//! the text and the JSON form each print to and parse from (C104).
//! Portable: it carries no account, realm or view, so it is handed between
//! people, agents and accounts.
//!
//! A tree is always *lowered*: the shorthand of the text (`"T">=90`,
//! `line(P).avg>=20`, `sum("T")`) never appears in it. [`check`] states
//! what a tree must satisfy to be one the printer can print and the
//! parser would give back; the parser's output satisfies it by
//! construction, and a tree arriving as JSON is checked before use.
//!
//! # As built
//!
//! **A path names a node.** One walk numbers a query's nodes ([`nodes`])
//! and replaces one of them by a constant ([`forced`]), so what a path
//! names and what a substitution replaces cannot differ: the children of
//! the root are `0`, `1`, …, and a root that is no and is `0`; a child
//! of an and, an or or a `holds` is `<parent>.<n>`; what a not negates
//! or `undecided( … )` asks about is `<parent>.0`. Inside `line( … )`
//! and `linked( … )` the same rule holds with the term in the root's
//! place: the group's conjuncts are `<term>.<n>`, a group that is one
//! condition — an or and a not among them — holds it at `<term>.0`, and
//! below that a child of an and or an or is `<parent>.<n>` and what a
//! not negates `<parent>.0`. The root has no path, and the conditions
//! inside a `sum( … )` or a projection take none. The substitution
//! rebuilds the tree around the node as it was: nothing reordered,
//! flattened, merged or simplified (invariant 1), so
//! `line(true() arg1>=90)` and `(a false()) b` are what it prints. The
//! binder numbers its terms by the same two functions (`bind.rs`). Paths
//! belong to the exact query an answer returned; after an edit, use the
//! next answer's. `true()` and `false()` are what a forced node prints,
//! and are legal wherever a term is, inside a member group too.

use serde::Serialize;

use crate::error::{ErrorKind, LanguageError};
use crate::group::Slots;
use crate::{print, template};

/// A number of the language. A whole value is always [`Number::Int`] —
/// `90.0` is `90` — so a number has one spelling and one tree.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Number {
    Int(i64),
    Float(f64),
}

impl Number {
    /// The one constructor that keeps a whole value whole: every whole
    /// value an i64 holds (from -2^63 up to, not including, 2^63) is an
    /// `Int`, which is exactly what the parser reads such digits as.
    pub fn from_f64(f: f64) -> Number {
        const TWO_63: f64 = 9_223_372_036_854_775_808.0;
        if f.fract() == 0.0 && (-TWO_63..TWO_63).contains(&f) {
            Number::Int(f as i64)
        } else {
            Number::Float(f)
        }
    }

    pub fn as_f64(self) -> f64 {
        match self {
            Number::Int(i) => i as f64,
            Number::Float(f) => f,
        }
    }
}

/// The right-hand side of a test.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Value {
    Text(String),
    Number(Number),
    /// `a..b`, inclusive; a side may be blank, never both.
    Range {
        #[serde(skip_serializing_if = "Option::is_none")]
        from: Option<Number>,
        #[serde(skip_serializing_if = "Option::is_none")]
        to: Option<Number>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    /// `:` — contains, or picks among a closed set's values.
    Contains,
    /// `=` — the whole value; the only operator a range takes.
    Eq,
    /// `~` — a pattern.
    Match,
    Gt,
    Ge,
    Lt,
    Le,
}

impl Op {
    /// Every operator, `>=` before the `>` it opens with.
    pub const ALL: [Op; 7] = [
        Op::Ge,
        Op::Le,
        Op::Gt,
        Op::Lt,
        Op::Eq,
        Op::Contains,
        Op::Match,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Op::Contains => ":",
            Op::Eq => "=",
            Op::Match => "~",
            Op::Gt => ">",
            Op::Ge => ">=",
            Op::Lt => "<",
            Op::Le => "<=",
        }
    }

    pub fn parse(s: &str) -> Option<Op> {
        Op::ALL.into_iter().find(|op| op.as_str() == s)
    }

    /// The operator `text` opens with.
    pub(crate) fn opening(text: &str) -> Option<Op> {
        Op::ALL.into_iter().find(|op| text.starts_with(op.as_str()))
    }

    pub fn is_ordering(self) -> bool {
        matches!(self, Op::Gt | Op::Ge | Op::Lt | Op::Le)
    }
}

/// The collection a member group ranges over.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Collection {
    /// `line( … )` — one displayed occurrence.
    Lines,
    /// `linked( … )` — one link group.
    Links,
}

impl Collection {
    pub fn call(self) -> &'static str {
        match self {
            Collection::Lines => "line",
            Collection::Links => "linked",
        }
    }
}

/// A node of the item-level tree. Its JSON is each variant's name over
/// what it holds, and the last four's their fields alone (`json.rs`
/// reads it).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Node {
    /// And. Two or more children; none only at the root, the empty query.
    All(Vec<Node>),
    /// Or. Two or more children.
    Any(Vec<Node>),
    Not(Box<Node>),
    Undecided(Probe),
    /// `true()` / `false()` — what `--explain` prints for a forced node.
    Const(bool),
    Has(String),
    Is(String),
    /// At-least-N-of, with a lower and an upper bound (C91); one at least.
    #[serde(untagged)]
    Holds {
        #[serde(rename = "holds")]
        of: Vec<Node>,
        #[serde(skip_serializing_if = "Option::is_none")]
        min: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        max: Option<u32>,
    },
    /// `field op value`; a quoted phrase is `text:` with its phrase.
    #[serde(untagged)]
    Test {
        field: String,
        op: Op,
        value: Value,
    },
    /// Conditions that hold together on one member (C92).
    #[serde(untagged)]
    Members {
        #[serde(rename = "exists")]
        of: Collection,
        #[serde(rename = "where")]
        where_: Box<Member>,
    },
    /// A comparison on a computed value: a `pseudo.` name or a `sum`.
    #[serde(untagged)]
    Compare {
        value: ValueRef,
        op: Op,
        #[serde(rename = "number")]
        rhs: Value,
    },
}

/// What `undecided( … )` asks about: a thing's value, or a term's truth.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Probe {
    Thing(ValueRef),
    Term(Box<Node>),
}

/// A node inside a member group.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Member {
    All(Vec<Member>),
    Any(Vec<Member>),
    Not(Box<Member>),
    Const(bool),
    Is(String),
    #[serde(untagged)]
    Test {
        attr: String,
        op: Op,
        value: Value,
    },
}

/// Something with a value: what a comparison, a sum or a sort consumes.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ValueRef {
    Field(String),
    Sum {
        lines: Box<Member>,
        slot: String,
    },
    /// `sum(a, 2*b …)`: the item's values added, each under its weight
    /// (C215). Made by [`sum_of`], held to [`check`]'s rules: two terms at
    /// least, or one weighed; each a field, a computed value, a line's
    /// sum, or — under a sum that stands alone — a sum of several itself.
    #[serde(rename = "sum_of")]
    WeighedSum(Vec<Weighed>),
    #[serde(untagged)]
    Pseudo {
        #[serde(rename = "pseudo")]
        name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        slot: Option<String>,
    },
    /// `line(P).<slot>`. A comparison on one lowers into the group, so in
    /// a query tree it appears only under `undecided( … )`; `--sort` and
    /// `--sum` take one directly.
    #[serde(untagged)]
    Projection {
        lines: Box<Member>,
        slot: String,
    },
}

/// One term of a [`ValueRef::WeighedSum`]: a value and its weight, which
/// is [`Weighed::ONE`] where none is written — never printed, and absent
/// from the JSON — so that a weight of 1 is no weight wherever it was
/// written, and the tree is one per meaning.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Weighed {
    #[serde(skip_serializing_if = "Weighed::is_one")]
    pub weight: Number,
    pub value: ValueRef,
}

impl Node {
    /// `line( … )`: the item carries a line that `where_` selects.
    pub(crate) fn lines(where_: Member) -> Node {
        Node::Members {
            of: Collection::Lines,
            where_: Box::new(where_),
        }
    }
}

impl Member {
    /// A test of a text: `template="…"`, `source=explicit`.
    pub(crate) fn text(attr: &str, op: Op, text: &str) -> Member {
        Member::Test {
            attr: attr.to_string(),
            op,
            value: Value::Text(text.to_string()),
        }
    }
}

impl Weighed {
    pub const ONE: Number = Number::Int(1);

    fn is_one(weight: &Number) -> bool {
        *weight == Weighed::ONE
    }

    /// Whether a weight is written: any but [`Weighed::ONE`].
    pub fn weighed(&self) -> bool {
        !Weighed::is_one(&self.weight)
    }
}

/// A value from a sum's terms (C215; the module doc's rule that a tree is
/// one per meaning): a lone term with no weight is itself, so
/// `sum(1*"T")` is the tree `sum("T")` gives; any other list is a
/// [`ValueRef::WeighedSum`] of its terms in their order. What a lone
/// term of another kind is to a person's text is the parser's to say: it
/// refuses `sum(pseudo.total_life)`, which is `pseudo.total_life`.
pub fn sum_of(mut terms: Vec<Weighed>) -> ValueRef {
    if terms.len() == 1 && !terms[0].weighed() {
        return terms.remove(0).value;
    }
    ValueRef::WeighedSum(terms)
}

/// Nodes as one: one alone is itself, any other number `group` of them.
pub fn grouped<T>(mut of: Vec<T>, group: fn(Vec<T>) -> T) -> T {
    match of.len() {
        1 => of.remove(0),
        _ => group(of),
    }
}

// ---- names ---------------------------------------------------------------

/// Words the grammar keeps: a name is never one of them.
pub(crate) const KEYWORDS: [&str; 3] = ["and", "or", "not"];

pub(crate) fn is_keyword(word: &str) -> bool {
    KEYWORDS.iter().any(|k| k.eq_ignore_ascii_case(word))
}

pub(crate) fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// One segment of a name: letters, digits and underscores, never starting
/// with a digit; a hyphen is never part of a name.
pub(crate) fn is_segment(s: &str) -> bool {
    let mut chars = s.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
        && chars.all(is_word_char)
        && !is_keyword(s)
}

/// A field's, a computed value's or a member's name as the language spells it: in
/// lowercase, the one spelling every table gives a name (the property and
/// totals tables refuse another), where binding reads a name in any case
/// (B1). Each reader of a query makes it, the parser of its text and the
/// reader of its tree, never the printer, so a value has one text in a
/// query's print, its values and each comparison of them, however it was
/// sent, and parsing that text gives the tree back.
pub(crate) fn spelled(name: &str) -> String {
    name.to_ascii_lowercase()
}

/// A name, possibly dotted (`sockets.red`, `price.amount`).
pub(crate) fn is_name(s: &str) -> bool {
    !s.is_empty() && s.split('.').all(is_segment)
}

/// Whether a name is the computed namespace's — `pseudo`, or `pseudo.…`
/// — in any case, as every name is read (else `has:Pseudo.DPS`
/// offers no reading).
pub(crate) fn is_computed(name: &str) -> bool {
    name.get(..6)
        .is_some_and(|head| head.eq_ignore_ascii_case("pseudo"))
        && name
            .get(6..)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
}

/// The words that name a number (`template.rs`).
pub fn is_slot_word(s: &str) -> bool {
    matches!(s, "low" | "high" | "avg") || arg_index(s).is_some()
}

/// `arg<N>`, counting from 1.
pub(crate) fn arg_index(s: &str) -> Option<usize> {
    let digits = s.strip_prefix("arg")?;
    if digits.is_empty() || digits.starts_with('0') || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

// ---- paths -----------------------------------------------------------------

/// The path of the `n`th child of the node at `parent`: of an and, an or
/// or a `holds`, and of a member group's conjuncts under their term. The
/// children of the root carry no prefix.
pub(crate) fn child_path(parent: &str, n: usize) -> String {
    if parent.is_empty() {
        n.to_string()
    } else {
        format!("{parent}.{n}")
    }
}

/// `children` rebuilt by `each`, given its path as each is.
fn numbered<T>(children: &[T], parent: &str, mut each: impl FnMut(&T, &str) -> T) -> Vec<T> {
    children
        .iter()
        .enumerate()
        .map(|(n, child)| each(child, &child_path(parent, n)))
        .collect()
}

/// The path of the one node under the node at `parent`: what a not
/// negates, what `undecided( … )` asks about, a member group's one
/// condition — and, under no parent, a root that is no and.
pub(crate) fn sole_path(parent: &str) -> String {
    child_path(parent, 0)
}

/// A node of a query a path names (the module doc).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pathed {
    pub path: String,
    /// The node, as the canonical text prints it.
    pub text: String,
    /// Whether it is a condition inside `line( … )` or `linked( … )`,
    /// which holds of one member and has no outcome on an item.
    pub inside: bool,
}

/// What [`walk`] shows its visitor: a node of the item's tree, or a
/// condition inside a member group.
enum At<'a> {
    Node(&'a Node),
    Inside(Collection, &'a Member),
}

/// The one walk that numbers a query's nodes (the module doc): each is
/// shown to `visit` before its children, and one it answers with a
/// constant is replaced by it.
fn walk(root: &Node, visit: &mut dyn FnMut(&str, At<'_>) -> Option<bool>) -> Node {
    match root {
        Node::All(children) => Node::All(numbered(children, "", |c, at| walk_node(c, at, visit))),
        other => walk_node(other, &sole_path(""), visit),
    }
}

fn walk_node(node: &Node, path: &str, visit: &mut dyn FnMut(&str, At<'_>) -> Option<bool>) -> Node {
    if let Some(value) = visit(path, At::Node(node)) {
        return Node::Const(value);
    }
    let mut each = |children: &[Node]| numbered(children, path, |c, at| walk_node(c, at, visit));
    match node {
        Node::All(children) => Node::All(each(children)),
        Node::Any(children) => Node::Any(each(children)),
        Node::Holds { of, min, max } => Node::Holds {
            of: each(of),
            min: *min,
            max: *max,
        },
        Node::Not(inner) => Node::Not(Box::new(walk_node(inner, &sole_path(path), visit))),
        Node::Undecided(Probe::Term(inner)) => Node::Undecided(Probe::Term(Box::new(walk_node(
            inner,
            &sole_path(path),
            visit,
        )))),
        Node::Members { of, where_ } => Node::Members {
            of: *of,
            // the group's conjuncts are numbered under their term, as the
            // root's children are under no prefix; a group of one
            // condition holds that one
            where_: Box::new(match where_.as_ref() {
                Member::All(children) => Member::All(numbered(children, path, |c, at| {
                    walk_member(*of, c, at, visit)
                })),
                other => walk_member(*of, other, &sole_path(path), visit),
            }),
        },
        Node::Undecided(Probe::Thing(_))
        | Node::Const(_)
        | Node::Test { .. }
        | Node::Has(_)
        | Node::Is(_)
        | Node::Compare { .. } => node.clone(),
    }
}

fn walk_member(
    of: Collection,
    member: &Member,
    path: &str,
    visit: &mut dyn FnMut(&str, At<'_>) -> Option<bool>,
) -> Member {
    if let Some(value) = visit(path, At::Inside(of, member)) {
        return Member::Const(value);
    }
    let mut each =
        |children: &[Member]| numbered(children, path, |c, at| walk_member(of, c, at, visit));
    match member {
        Member::All(children) => Member::All(each(children)),
        Member::Any(children) => Member::Any(each(children)),
        Member::Not(inner) => {
            Member::Not(Box::new(walk_member(of, inner, &sole_path(path), visit)))
        }
        Member::Const(_) | Member::Test { .. } | Member::Is(_) => member.clone(),
    }
}

/// Every node of the query that has a path, a parent before its
/// children: what `--explain` takes, and what its refusal lists.
pub fn nodes(root: &Node) -> Vec<Pathed> {
    let mut out = Vec::new();
    walk(root, &mut |path, at| {
        out.push(match at {
            At::Node(node) => Pathed {
                path: path.to_string(),
                text: print::print(node),
                inside: false,
            },
            At::Inside(of, member) => Pathed {
                path: path.to_string(),
                text: print::print_group(of, member),
                inside: true,
            },
        });
        None
    });
    out
}

/// The query with the node at `path` replaced by `true()` or `false()`
/// and nothing else changed, or none where the query has no such node.
pub fn forced(root: &Node, path: &str, value: bool) -> Option<Node> {
    let mut found = false;
    let out = walk(root, &mut |at, _| {
        (at == path).then(|| {
            found = true;
            value
        })
    });
    found.then_some(out)
}

/// `sum(line(P).slot)`: the sum over the lines a line term selects at one
/// slot — what the trade translation's one maker of a stat's value builds
/// from (`trade/translate.rs`, `stat_value`); none where the term is no
/// `line( … )`.
pub(crate) fn line_sum(term: &Node, slot: &str) -> Option<ValueRef> {
    match term {
        Node::Members {
            of: Collection::Lines,
            where_,
        } => Some(ValueRef::Sum {
            lines: where_.clone(),
            slot: slot.to_string(),
        }),
        _ => None,
    }
}

// ---- validity --------------------------------------------------------------

fn invalid(kind: ErrorKind, message: impl Into<String>) -> LanguageError {
    LanguageError::new(kind, message)
}

/// How deep a query nests, at most (C109; the owner: "32").
/// Each `( )`, `not`, `holds( )` and `undecided( )` around a term is a
/// level, inside a line's group as outside it; `line( … )`, `linked( … )`
/// and `sum( … )` are terms and no level, since none nests in itself.
///
/// Every reader of a query recurses, and a query past the stack aborts a
/// resident process where malformed input is a structured error. The
/// shallowest abort measured was 102 levels of `undecided(`, a debug build
/// on a 2 MB thread, the smallest stack a search runs on; a third of it
/// leaves room for a reader that costs more a level.
///
/// Two readers hold it, since each recurses on its own input: the parser
/// counts what is written as it descends, so redundant parentheses — which
/// leave no node — are levels too; [`check`] counts a tree as its text
/// shows it, so a tree the parser gave is never deeper than its text was.
pub const MAX_DEPTH: usize = 32;

/// The refusal of a query nested past [`MAX_DEPTH`]: one maker, for the
/// text and for the tree.
pub(crate) fn too_deep() -> LanguageError {
    invalid(
        ErrorKind::TooDeep,
        format!(
            "a query nests at most {MAX_DEPTH} deep and this one goes deeper: each `( )`, `not`, `holds( )` and `undecided( )` around a term is one level; a refinement goes beside its query, `(a) b c`, never around it, `((a) b) c`"
        ),
    )
}

/// The levels above a node's deepest term, the node standing where a
/// whole sequence may: its own and / or is written without parentheses.
fn depth_of_sequence(node: &Node) -> usize {
    match node {
        Node::All(children) | Node::Any(children) => {
            children.iter().map(depth_of_term).max().unwrap_or(0)
        }
        other => depth_of_term(other),
    }
}

/// The same, the node standing as one term: an and / or is parenthesised.
fn depth_of_term(node: &Node) -> usize {
    match node {
        Node::All(_) | Node::Any(_) => 1 + depth_of_sequence(node),
        Node::Not(inner) => 1 + depth_of_term(inner),
        Node::Holds { of, .. } => 1 + of.iter().map(depth_of_sequence).max().unwrap_or(0),
        Node::Undecided(Probe::Term(term)) => 1 + depth_of_sequence(term),
        Node::Undecided(Probe::Thing(value)) => 1 + depth_of_value(value),
        Node::Members { where_, .. } => depth_of_members(where_),
        Node::Compare { value, .. } => depth_of_value(value),
        Node::Const(_) | Node::Test { .. } | Node::Has(_) | Node::Is(_) => 0,
    }
}

fn depth_of_value(value: &ValueRef) -> usize {
    match value {
        ValueRef::Sum { lines, .. } | ValueRef::Projection { lines, .. } => depth_of_members(lines),
        // a sum is a term and no level, of several values as of one line
        ValueRef::WeighedSum(terms) => terms
            .iter()
            .map(|term| depth_of_value(&term.value))
            .max()
            .unwrap_or(0),
        ValueRef::Field(_) | ValueRef::Pseudo { .. } => 0,
    }
}

/// A group's conditions, standing where the call's own parentheses hold
/// them.
fn depth_of_members(member: &Member) -> usize {
    match member {
        Member::All(children) | Member::Any(children) => {
            children.iter().map(depth_of_member).max().unwrap_or(0)
        }
        other => depth_of_member(other),
    }
}

fn depth_of_member(member: &Member) -> usize {
    match member {
        Member::All(_) | Member::Any(_) => 1 + depth_of_members(member),
        Member::Not(inner) => 1 + depth_of_member(inner),
        Member::Const(_) | Member::Test { .. } | Member::Is(_) => 0,
    }
}

/// Whether this tree is one the language can say: what the printer prints
/// and the parser gives back. The parser's trees pass by construction; a
/// tree that arrived as JSON is checked here before anything reads it —
/// its depth first ([`MAX_DEPTH`]), since every later reader recurses.
pub fn check(root: &Node) -> Result<(), LanguageError> {
    if depth_of_sequence(root) > MAX_DEPTH {
        return Err(too_deep());
    }
    match root {
        Node::All(children) if children.is_empty() => Ok(()),
        node => check_node(node),
    }
}

/// An and's or an or's members, two at least, each by `each`.
fn check_group<T>(
    children: &[T],
    what: &str,
    each: fn(&T) -> Result<(), LanguageError>,
) -> Result<(), LanguageError> {
    let n = children.len();
    if n < 2 {
        return Err(invalid(
            ErrorKind::Tree,
            format!(
                "`{what}` holds {n} of its two or more members: a group of one is its member, and only the root may be empty"
            ),
        ));
    }
    children.iter().try_for_each(each)
}

fn check_node(node: &Node) -> Result<(), LanguageError> {
    match node {
        Node::All(children) => check_group(children, "all", check_node),
        Node::Any(children) => check_group(children, "any", check_node),
        Node::Not(inner) => check_node(inner),
        Node::Holds { of, min, max } => {
            if of.is_empty() {
                return Err(invalid(ErrorKind::Tree, "`holds` counts no query"));
            }
            match (min, max) {
                (None, None) => {
                    return Err(invalid(
                        ErrorKind::HoldsNeedsBound,
                        "`holds` needs how many: a lower bound, an upper bound or both",
                    ));
                }
                (Some(a), Some(b)) if a > b => {
                    return Err(invalid(
                        ErrorKind::Tree,
                        format!("`holds` from {a} to {b} is an empty range"),
                    ));
                }
                _ => {}
            }
            of.iter().try_for_each(check_node)
        }
        Node::Undecided(Probe::Thing(value)) => check_value_ref(value, &|asked| {
            print::print(&Node::Undecided(Probe::Thing(asked.clone())))
        }),
        Node::Undecided(Probe::Term(term)) => check_node(term),
        Node::Const(_) => Ok(()),
        Node::Test { field, op, value } => {
            check_field(field)?;
            // a field that takes a text, asked with an ordering: its own
            // words, whatever the operand, as the parser says them
            if crate::bind::is_text_field(field) && op.is_ordering() {
                return Err(crate::bind::text_takes(field));
            }
            if let (true, Value::Number(n)) = (crate::bind::is_text_field(field), value) {
                return Err(number_on_text(field, *n));
            }
            if field == "text" && *op == Op::Contains && *value == Value::Text(String::new()) {
                return Err(invalid(ErrorKind::Tree, "an empty phrase finds nothing"));
            }
            check_test(*op, value)
        }
        Node::Has(name) | Node::Is(name) => check_plain_name(name),
        Node::Members { of, where_ } => check_members(*of, where_, None, &|asked| {
            print::print(&Node::Members {
                of: *of,
                where_: Box::new(asked.clone()),
            })
        }),
        Node::Compare { value, op, rhs } => {
            match value {
                ValueRef::Pseudo { .. } | ValueRef::Sum { .. } | ValueRef::WeighedSum(_) => {}
                ValueRef::Field(_) => {
                    return Err(invalid(
                        ErrorKind::Tree,
                        "a comparison on a field is a `field` test, never a `value` one",
                    ));
                }
                ValueRef::Projection { .. } => {
                    return Err(invalid(
                        ErrorKind::Tree,
                        "a comparison on `line(P).<slot>` lowers into the group: `line(P <slot> …)`",
                    ));
                }
            }
            check_value_ref(value, &|asked| {
                print::print(&Node::Compare {
                    value: asked.clone(),
                    op: *op,
                    rhs: rhs.clone(),
                })
            })?;
            match rhs {
                Value::Text(_) => Err(invalid(
                    ErrorKind::ComparisonNeedsNumber,
                    "a computed value compares with a number",
                )),
                _ if *op == Op::Contains || *op == Op::Match => Err(invalid(
                    ErrorKind::ComparisonNeedsNumber,
                    "a computed value takes = > >= < <=",
                )),
                _ => check_test(*op, rhs),
            }
        }
    }
}

fn check_plain_name(name: &str) -> Result<(), LanguageError> {
    if is_name(name) {
        Ok(())
    } else {
        Err(invalid(
            ErrorKind::Tree,
            format!("`{name}` is not a name: letters, digits and underscores, dotted"),
        ))
    }
}

fn check_field(field: &str) -> Result<(), LanguageError> {
    check_plain_name(field)?;
    if field == "realm" {
        return Err(realm_is_scope());
    }
    if field == "has" || field == "is" {
        return Err(invalid(
            ErrorKind::Tree,
            format!("`{field}:` is its own node, never a field"),
        ));
    }
    if is_computed(field) {
        return Err(invalid(
            ErrorKind::Tree,
            "a `pseudo.` name is a computed value: a `value` comparison, never a `field` test",
        ));
    }
    if is_slot_word(field) {
        return Err(slot_outside_group(field));
    }
    Ok(())
}

pub(crate) fn realm_is_scope() -> LanguageError {
    invalid(
        ErrorKind::RealmIsScope,
        "the realm is the search's scope, never a term: name it outside the query — pc, xbox, sony, poe2, or all",
    )
}

pub(crate) fn slot_outside_group(word: &str) -> LanguageError {
    invalid(
        ErrorKind::SlotOutsideGroup,
        format!(
            "`{word}` names a number of one line, so it lives inside that line's group: line(\"…\" {word}>=…)"
        ),
    )
}

fn check_test(op: Op, value: &Value) -> Result<(), LanguageError> {
    match value {
        Value::Range { from, to } => {
            if op != Op::Eq {
                return Err(invalid(
                    ErrorKind::RangeNeedsEquals,
                    "a range `a..b` takes `=`",
                ));
            }
            match (from, to) {
                (None, None) => Err(invalid(ErrorKind::Tree, "a range needs one side at least")),
                (Some(a), Some(b)) if a.as_f64() > b.as_f64() => {
                    Err(invalid(ErrorKind::Tree, "a range runs from low to high"))
                }
                _ => check_numbers(from.iter().chain(to.iter())),
            }
        }
        Value::Number(n) => check_numbers(std::iter::once(n)),
        Value::Text(_) if op.is_ordering() => Err(invalid(
            ErrorKind::ComparisonNeedsNumber,
            "> >= < <= compare with a number",
        )),
        Value::Text(_) => Ok(()),
    }
}

/// Every number a tree holds but a weight — a bound, a range's ends, a
/// line's condition — canonical, and one a query reads
/// ([`crate::exact::query_reads`]), judged by the text it prints as: the
/// parser's rule, held for a tree however it arrived. A JSON number is
/// the float it decodes to, so `84.000000000000001` sent as a tree is 84.
fn check_numbers<'a>(numbers: impl Iterator<Item = &'a Number>) -> Result<(), LanguageError> {
    for n in numbers {
        let written = canonical(n)?;
        if !crate::exact::query_reads(&written) {
            return Err(number_refused(&written));
        }
    }
    Ok(())
}

/// A number's text, where the number is finite and a whole one is whole.
fn canonical(n: &Number) -> Result<String, LanguageError> {
    match n {
        Number::Float(f) if !f.is_finite() || Number::from_f64(*f) != *n => Err(invalid(
            ErrorKind::Tree,
            "a number is finite, and a whole one is written whole",
        )),
        _ => Ok(print::number_text(*n)),
    }
}

/// The refusal of a number a query does not read, `written` as it was
/// typed or as a tree's number prints: what the rule is, and the nearest
/// number it reads where there is one
/// ([`crate::exact::nearest_query_number`]). One maker, for the text and
/// for the tree.
pub(crate) fn number_refused(written: &str) -> LanguageError {
    let refused = format!(
        "a number in a query is {}, and `{written}` is not one",
        crate::exact::QUERY_RULE
    );
    invalid(
        ErrorKind::Unexpected,
        match crate::exact::nearest_query_number(written) {
            Some(near) => format!("{refused}: the nearest one is {}", print::number_text(near)),
            None => refused,
        },
    )
}

/// The refusal of a number held as the value of a text field or of a
/// line's `template`, which only a tree built by hand holds: the parser
/// and the JSON reader make it the text it is written as.
pub(crate) fn number_on_text(name: &str, n: Number) -> LanguageError {
    invalid(
        ErrorKind::Tree,
        format!(
            "`{name}` takes a text, and a number for it is the text it is written as: \"{}\"",
            print::number_text(n)
        ),
    )
}

/// A value alone: what `--sort` and `--sum` take, a reading printed as
/// the value it is.
pub(crate) fn check_value(value: &ValueRef) -> Result<(), LanguageError> {
    if depth_of_value(value) > MAX_DEPTH {
        return Err(too_deep());
    }
    check_value_ref(value, &print::print_value)
}

fn check_value_ref(
    value: &ValueRef,
    shown: &dyn Fn(&ValueRef) -> String,
) -> Result<(), LanguageError> {
    match value {
        ValueRef::Field(name) => check_field(name),
        ValueRef::Pseudo { name, slot } => {
            if !is_segment(name) {
                return Err(invalid(
                    ErrorKind::Tree,
                    format!(
                        "`{name}` is not a computed value's name: one word of letters, digits and underscores"
                    ),
                ));
            }
            match slot {
                Some(slot) if !is_slot_word(slot) => Err(invalid(
                    ErrorKind::Tree,
                    format!("`{slot}` is not a slot word: low, high, avg, arg1, arg2 …"),
                )),
                _ => Ok(()),
            }
        }
        ValueRef::Sum { lines, slot } => {
            check_members(Collection::Lines, lines, Some(slot), &|asked| {
                shown(&ValueRef::Sum {
                    lines: Box::new(asked.clone()),
                    slot: slot.clone(),
                })
            })
        }
        ValueRef::Projection { lines, slot } => {
            check_members(Collection::Lines, lines, Some(slot), &|asked| {
                shown(&ValueRef::Projection {
                    lines: Box::new(asked.clone()),
                    slot: slot.clone(),
                })
            })
        }
        ValueRef::WeighedSum(terms) => check_weighed_sum(terms, 1, shown),
    }
}

/// How many sums of several values stand one inside another, at most
/// (C215): a sum may hold one, which keeps its own weight — a pair's
/// mean under a group's weight, `sum(0.0001*sum(0.5*"T".arg1,
/// 0.5*"T".arg2))`, where one flat list would need a weight of 0.00005
/// the language does not read — and that one holds none, so a sum is a
/// term and no level of [`MAX_DEPTH`].
pub(crate) const SUM_LEVELS: usize = 2;

/// The refusal of a sum of several values inside a sum inside a sum
/// ([`SUM_LEVELS`]): one maker, for the text and for the tree, which adds
/// the reading where it can make one.
pub(crate) fn sum_in_sum_in_sum() -> LanguageError {
    invalid(
        ErrorKind::Unexpected,
        "a sum inside a sum holds no sum of several values: write its terms in the sum that holds it, each weight times its sum's weight",
    )
}

/// A sum of several values (the variant's doc), at `level` of
/// [`SUM_LEVELS`]; each refusal shows its reading as `shown` prints the
/// value where it stands — alone, compared, or asked by `undecided( … )`.
fn check_weighed_sum(
    terms: &[Weighed],
    level: usize,
    shown: &dyn Fn(&ValueRef) -> String,
) -> Result<(), LanguageError> {
    match terms {
        [] => {
            return Err(invalid(
                ErrorKind::Unexpected,
                "`sum( … )` adds values, and this one names none",
            ));
        }
        [lone] if !lone.weighed() => {
            return Err(invalid(
                ErrorKind::Unexpected,
                "a sum of one value with no weight is that value: ask it alone, or weigh it (2*…)",
            )
            .with_readings(vec![shown(&lone.value)]));
        }
        _ => {}
    }
    // every weight first, at every level, before any is multiplied
    weights_read(terms)?;
    // a reading replaces one term and keeps the rest, so a term's refusal
    // offers its readings only where every other term passes
    let mut refused = (0..terms.len()).filter_map(|at| check_term(terms, at, level, shown).err());
    match (refused.next(), refused.next()) {
        (None, _) => Ok(()),
        (Some(e), None) => Err(e),
        (Some(e), Some(_)) => Err(e.with_readings(Vec::new())),
    }
}

/// One term of a sum of several values, each refusal with its readings
/// printed as the whole sum with this term replaced.
fn check_term(
    terms: &[Weighed],
    at: usize,
    level: usize,
    shown: &dyn Fn(&ValueRef) -> String,
) -> Result<(), LanguageError> {
    let term = &terms[at];
    // the sum with this term's value replaced, printed where it stands
    let with = |asked: ValueRef| {
        let mut terms = terms.to_vec();
        terms[at].value = asked;
        ValueRef::WeighedSum(terms)
    };
    let inside = |asked: &ValueRef| shown(&with(asked.clone()));
    if term.weight == Number::Int(0) {
        let rest: Vec<Weighed> = terms
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != at)
            .map(|(_, t)| t.clone())
            .collect();
        return Err(invalid(
            ErrorKind::Unexpected,
            "a weight of 0 adds nothing: leave the term out",
        )
        .with_readings(
            (!rest.is_empty())
                .then(|| shown(&sum_of(rest)))
                .into_iter()
                .collect(),
        ));
    }
    match &term.value {
        ValueRef::Field(_) | ValueRef::Pseudo { .. } | ValueRef::Sum { .. } => {
            check_value_ref(&term.value, &inside)?;
        }
        ValueRef::Projection { lines, slot } => {
            return Err(invalid(
                ErrorKind::Unexpected,
                "a term of a sum is a line's sum over the occurrences it selects, never one occurrence's number",
            )
            .with_readings(vec![inside(&ValueRef::Sum {
                lines: lines.clone(),
                slot: slot.clone(),
            })]));
        }
        ValueRef::WeighedSum(inner) if level < SUM_LEVELS => {
            check_weighed_sum(inner, level + 1, &inside)?;
        }
        ValueRef::WeighedSum(inner) => {
            // its terms written in the sum that holds it, each weight
            // times its sum's — where every product is a weight the
            // language reads and none is a sum of several again
            let lifted: Option<Vec<Weighed>> = inner
                .iter()
                .map(|t| {
                    let product = crate::exact::Exact::of(term.weight.as_f64())
                        .times(crate::exact::Exact::of(t.weight.as_f64()))?;
                    let weight = Number::from_f64(product.as_f64());
                    (crate::exact::weight_reads(&print::number_text(weight))
                        && !matches!(t.value, ValueRef::WeighedSum(_)))
                    .then(|| Weighed {
                        weight,
                        value: t.value.clone(),
                    })
                })
                .collect();
            let reading = lifted.map(|lifted| {
                let mut flat = terms[..at].to_vec();
                flat.extend(lifted);
                flat.extend_from_slice(&terms[at + 1..]);
                shown(&sum_of(flat))
            });
            return Err(sum_in_sum_in_sum().with_readings(reading.into_iter().collect()));
        }
    }
    Ok(())
}

/// Every weight of a sum of several values, and of each sum inside it
/// however deep, canonical and one the search takes
/// ([`crate::exact::weight_reads`]): read before any weight is multiplied,
/// as a lifted reading of a third level does.
fn weights_read(terms: &[Weighed]) -> Result<(), LanguageError> {
    for term in terms {
        // the weight's rule, narrower than a number's, says its own bound
        let written = canonical(&term.weight)?;
        if !crate::exact::weight_reads(&written) {
            return Err(weight_refused(&written));
        }
        if let ValueRef::WeighedSum(inner) = &term.value {
            weights_read(inner)?;
        }
    }
    Ok(())
}

/// The refusal of a weight the search does not take: one maker, for the
/// text and for the tree.
pub(crate) fn weight_refused(written: &str) -> LanguageError {
    invalid(
        ErrorKind::Unexpected,
        format!(
            "a weight has {}, and `{written}` does not",
            crate::exact::WEIGHT_RULE
        ),
    )
}

/// A member group, and what its slot words read (`template.rs`;
/// `group::Slots`): a slot beside two rows of a mod named together is
/// refused, each reading that the check passes offered as `shown`
/// prints it; and where the group selects one quoted template, every
/// slot that template alone says the numbers of is checked against the
/// template's own.
fn check_members(
    of: Collection,
    where_: &Member,
    projected: Option<&str>,
    shown: &dyn Fn(&Member) -> String,
) -> Result<(), LanguageError> {
    let Some((slot, one, other)) = members_checked(of, where_, projected)? else {
        return Ok(());
    };
    let readings = [other, one]
        .into_iter()
        .map(|asked| asked_of_the_text(where_, asked))
        .filter(|reading| matches!(members_checked(of, reading, projected), Ok(None)))
        .map(|reading| shown(&reading))
        .collect();
    Err(invalid(
        ErrorKind::SlotOfTwoRows,
        format!(
            "`{slot}` names a number of one row, and {} and {} name two rows together: quote the row whose number is meant, and ask the other of the mod's text with template:",
            print::quoted_text(one),
            print::quoted_text(other)
        ),
    )
    .with_readings(readings))
}

/// The check of a member group. A slot beside two rows named together is
/// handed back with their templates, since only the group that was asked
/// offers readings.
fn members_checked<'a>(
    of: Collection,
    where_: &'a Member,
    projected: Option<&'a str>,
) -> Result<Option<(&'a str, &'a str, &'a str)>, LanguageError> {
    check_member(where_)?;
    if let Some(slot) = projected
        && !is_slot_word(slot)
    {
        return Err(invalid(
            ErrorKind::Tree,
            format!("`{slot}` is not a slot word: low, high, avg, arg1, arg2 …"),
        ));
    }
    if of != Collection::Lines {
        return Ok(None);
    }
    let quoted = template::selected(where_);
    if let Some(quoted) = quoted {
        template::check_typed(quoted)?;
    }
    let slots = Slots::of(where_, projected);
    if let Some(two_rows) = slots.of_two_rows() {
        return Ok(Some(two_rows));
    }
    if let Some(quoted) = quoted {
        for slot in slots.of_alone(quoted) {
            template::check_slot(quoted, slot)?;
        }
    }
    Ok(None)
}

/// The group with one quoted template asked of the mod's text instead,
/// wherever it sits: `template:` tests the whole text and names no row.
fn asked_of_the_text(member: &Member, quoted: &str) -> Member {
    let each = |children: &[Member]| {
        children
            .iter()
            .map(|c| asked_of_the_text(c, quoted))
            .collect()
    };
    match member {
        Member::All(children) => Member::All(each(children)),
        Member::Any(children) => Member::Any(each(children)),
        Member::Not(inner) => Member::Not(Box::new(asked_of_the_text(inner, quoted))),
        Member::Test {
            attr,
            op: Op::Eq,
            value: Value::Text(template),
        } if attr == "template" && template.to_lowercase() == quoted.to_lowercase() => {
            Member::Test {
                attr: attr.clone(),
                op: Op::Contains,
                value: Value::Text(template.clone()),
            }
        }
        other => other.clone(),
    }
}

fn check_member(member: &Member) -> Result<(), LanguageError> {
    match member {
        Member::All(children) => check_group(children, "all", check_member),
        Member::Any(children) => check_group(children, "any", check_member),
        Member::Not(inner) => check_member(inner),
        Member::Const(_) => Ok(()),
        Member::Is(name) => check_plain_name(name),
        Member::Test { attr, op, value } => {
            check_plain_name(attr)?;
            // a line's template takes a text, as a text field does
            if attr == "template" && op.is_ordering() {
                return Err(crate::bind::text_takes(attr));
            }
            if let ("template", Value::Number(n)) = (attr.as_str(), value) {
                return Err(number_on_text(attr, *n));
            }
            if let (true, Op::Eq, Value::Text(template)) = (attr == "template", op, value) {
                template::check_unsigned(template)?;
            }
            if attr == "has" || attr == "is" {
                return Err(invalid(
                    ErrorKind::Tree,
                    format!("`{attr}` is not a member's attribute"),
                ));
            }
            check_test(*op, value)
        }
    }
}
