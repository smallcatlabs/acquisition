//! The search form: one table, and the fold that makes a query of it.
//!
//! A row of [`LINES`] is one line of the form. Everything a line is
//! follows from its row: the inputs the page draws ([`Line::inputs`]),
//! the keys its texts take in the address ([`Texts`], which holds no
//! other key), and the terms it adds to the query ([`fold`]). To add a
//! field, add a row; there is no second place to name it.
//!
//! What a row means is written in the search's own language, as
//! `acq search --describe` prints it, with `#` where the number a person
//! typed goes. So the search's parser is the one authority on what a
//! term is, and a row is checked by asking the search to bind it (the
//! table's test). A person's free text never enters a text that is
//! parsed: words become a value of the tree, a number is read here and
//! written back as digits, and the query box is parsed whole and joined
//! as a tree.
//!
//! A form that does not make a query is no error of the state. The state
//! holds every text as typed; [`fold`] says what the texts mean. Only a
//! [`Meant`] can ask the search for a count or a row, and only [`fold`]
//! makes one, of a query the search bound. So a half-typed query draws
//! nothing by the types alone: there is no value to draw it with.

use std::collections::BTreeMap;

use acquisition_search::{LanguageError, Node, Number, Op, Value};
use serde::Serialize;

/// One line of the form.
#[derive(Debug)]
pub struct Line {
    /// The line's name: its input's key in the address and in an edit,
    /// or the stem of each part's (`quality.min`).
    pub name: &'static str,
    pub group: Group,
    /// What the page writes beside the inputs.
    pub label: &'static str,
    pub asks: Asks,
}

/// The form's groups, in the order the page draws them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    Top,
    Offense,
    Defense,
    Sockets,
    Requirements,
    Misc,
    Flags,
    Query,
}

impl Group {
    /// The words the page heads the group with, where it has a heading:
    /// the names the C++ app's user guide gives its filter groups (its
    /// page on searching, at `acquisition-qt@da7b3cd4`, "Filters", as
    /// claims). The top row and the query box stand unheaded.
    pub fn heading(self) -> Option<&'static str> {
        match self {
            Group::Top | Group::Query => None,
            Group::Offense => Some("Offense"),
            Group::Defense => Some("Defense"),
            Group::Sockets => Some("Sockets"),
            Group::Requirements => Some("Requirements"),
            Group::Misc => Some("Misc"),
            Group::Flags => Some("Flags"),
        }
    }
}

/// What a line asks a person for, and what the answer means. The variant
/// is the control drawn, the reading of its text and the term made, so a
/// box cannot be read as a number.
#[derive(Debug)]
pub enum Asks {
    /// One text: a part of a name. It means `field:text` over each field
    /// named, any of them.
    Words(&'static [&'static str]),
    /// A number for each part. Each means its own term.
    Numbers(&'static [Part]),
    /// A number for each part, which hold together on one member: the
    /// parts' terms inside one call of this name, `linked( … )`.
    Together(&'static str, &'static [Part]),
    /// A box. Ticked, it means the term.
    Ticked(&'static str),
    /// One of a list. It means the choice's term.
    OneOf(&'static [Choice]),
    /// The search's own language, as typed.
    Query,
}

/// One number of a line: its input and the term it means, `#` standing
/// for the number.
#[derive(Debug)]
pub struct Part {
    /// The input's own word, after the line's name in its key and beside
    /// its box on the page: `min`, `max`, `r`.
    pub part: &'static str,
    pub term: &'static str,
    /// Whether the number must be whole (a count of sockets).
    pub whole: bool,
}

/// One choice of a list: the value an edit carries, the words drawn, and
/// the term it means, none where it means nothing.
#[derive(Debug)]
pub struct Choice {
    pub value: &'static str,
    pub label: &'static str,
    pub term: &'static str,
}

const fn min(term: &'static str) -> Part {
    Part {
        part: "min",
        term,
        whole: false,
    }
}

const fn max(term: &'static str) -> Part {
    Part {
        part: "max",
        term,
        whole: false,
    }
}

const fn count(part: &'static str, term: &'static str) -> Part {
    Part {
        part,
        term,
        whole: true,
    }
}

const fn choice(value: &'static str, label: &'static str, term: &'static str) -> Choice {
    Choice { value, label, term }
}

const fn line(name: &'static str, group: Group, label: &'static str, asks: Asks) -> Line {
    Line {
        name,
        group,
        label,
        asks,
    }
}

/// The form, a line a row, in the order drawn. One row of each shape
/// stands here; the rest of the C++ app's form is rows added to this
/// table (the user guide's page on searching, at `acquisition-qt@da7b3cd4`,
/// "Filters", read as claims).
pub static LINES: &[Line] = &[
    line("tab", Group::Top, "Tab", Asks::Words(&["tab", "character"])),
    line(
        "name",
        Group::Top,
        "Name",
        Asks::Words(&["name", "typeline"]),
    ),
    line(
        "rarity",
        Group::Top,
        "Rarity",
        Asks::OneOf(&[
            choice("", "<any>", ""),
            choice("normal", "Normal", "rarity=normal"),
            choice("magic", "Magic", "rarity=magic"),
            choice("rare", "Rare", "rarity=rare"),
            choice("unique", "Unique", "rarity=unique"),
            choice("nonunique", "Any Non-Unique", "-rarity=unique"),
        ]),
    ),
    line(
        "sockets",
        Group::Sockets,
        "Sockets",
        Asks::Numbers(&[min("sockets>=#"), max("sockets<=#")]),
    ),
    line(
        "links",
        Group::Sockets,
        "Links",
        Asks::Numbers(&[min("links>=#"), max("links<=#")]),
    ),
    line(
        "colors",
        Group::Sockets,
        "Colors",
        Asks::Numbers(&[
            count("r", "sockets.red>=#"),
            count("g", "sockets.green>=#"),
            count("b", "sockets.blue>=#"),
        ]),
    ),
    line(
        "linked",
        Group::Sockets,
        "Linked",
        Asks::Together(
            "linked",
            &[
                count("r", "red>=#"),
                count("g", "green>=#"),
                count("b", "blue>=#"),
            ],
        ),
    ),
    line(
        "reqlevel",
        Group::Requirements,
        "R. Level",
        Asks::Numbers(&[min("reqlevel>=#"), max("reqlevel<=#")]),
    ),
    line(
        "quality",
        Group::Misc,
        "Quality",
        Asks::Numbers(&[min("quality>=#"), max("quality<=#")]),
    ),
    line(
        "level",
        Group::Misc,
        "Level",
        Asks::Numbers(&[min("level>=#"), max("level<=#")]),
    ),
    line(
        "map_tier",
        Group::Misc,
        "Map Tier",
        Asks::Numbers(&[min("map_tier>=#"), max("map_tier<=#")]),
    ),
    line(
        "ilvl",
        Group::Misc,
        "ilvl",
        Asks::Numbers(&[min("ilvl>=#"), max("ilvl<=#")]),
    ),
    line("priced", Group::Flags, "Priced", Asks::Ticked("has:priced")),
    line(
        "corrupted",
        Group::Flags,
        "Corrupted",
        Asks::Ticked("is:corrupted"),
    ),
    line(
        "fractured",
        Group::Flags,
        "Fractured",
        Asks::Ticked("is:fractured"),
    ),
    line("query", Group::Query, "Query", Asks::Query),
];

/// One input of the form: where a person types one text.
#[derive(Debug)]
pub struct Input {
    /// Its key in the address and in an edit: the line's name, or the
    /// line's name, a dot and the part's word.
    pub name: String,
    pub line: &'static Line,
    /// The part it is, where its line has parts.
    pub part: Option<&'static Part>,
}

impl Line {
    /// The line's inputs, in the order drawn: one, or one for each part.
    pub fn inputs(&'static self) -> Vec<Input> {
        match &self.asks {
            Asks::Numbers(parts) | Asks::Together(_, parts) => parts
                .iter()
                .map(|part| Input {
                    name: format!("{}.{}", self.name, part.part),
                    line: self,
                    part: Some(part),
                })
                .collect(),
            Asks::Words(_) | Asks::Ticked(_) | Asks::OneOf(_) | Asks::Query => vec![Input {
                name: self.name.to_string(),
                line: self,
                part: None,
            }],
        }
    }
}

/// The input of that name, where the form has one.
pub fn input(name: &str) -> Option<Input> {
    LINES
        .iter()
        .flat_map(Line::inputs)
        .find(|input| input.name == name)
}

/// The form's texts as typed, by input. It holds a text only under the
/// name of an input of [`LINES`], and never a blank one, so two forms
/// that read the same are equal and an address names no field the table
/// has dropped.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Texts {
    texts: BTreeMap<String, String>,
}

impl Texts {
    /// The text of the input `name` as typed: none typed, the empty
    /// text.
    pub fn get(&self, name: &str) -> &str {
        self.texts.get(name).map_or("", String::as_str)
    }

    /// The input `name` holds `text` from here on, whatever it reads as:
    /// a text is never refused. Whether the form has such an input; one
    /// it has not changes nothing.
    pub fn set(&mut self, name: &str, text: &str) -> bool {
        if input(name).is_none() {
            return false;
        }
        if text.trim().is_empty() {
            self.texts.remove(name);
        } else {
            self.texts.insert(name.to_string(), text.to_string());
        }
        true
    }

    /// Every text held, by its input's name, in name order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.texts
            .iter()
            .map(|(name, text)| (name.as_str(), text.as_str()))
    }
}

/// What a form's texts mean.
#[derive(Debug, Clone, PartialEq)]
pub struct Folded {
    /// The inputs whose text reads as nothing their line can take: a
    /// number that is none. Such an input adds no term and filters
    /// nothing, as one left blank (the C++ app draws it red).
    pub faults: Vec<Fault>,
    /// The query the rest make, or why they make none.
    pub meant: Result<Meant, Refusal>,
}

impl Folded {
    /// Whether a filter is in hand: the form means a query that is not
    /// the empty one, or a text is typed that does not yet make a query.
    /// It decides which opens a toggle changes and which places stand
    /// open by default.
    pub fn filters(&self) -> bool {
        self.meant.as_ref().map_or(true, Meant::filters)
    }
}

/// An input whose text its line cannot read, and what it takes, in
/// words for the person typing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Fault {
    pub input: String,
    pub words: &'static str,
}

/// A query the form means, which the search has bound. Only [`fold`]
/// makes one, so whatever takes a `Meant` asks the search nothing it
/// would refuse as a query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meant {
    text: String,
}

impl Meant {
    /// The query's canonical text, as the search prints its tree: the
    /// empty text for the empty query.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether it filters: any query but the empty one.
    pub fn filters(&self) -> bool {
        !self.text.is_empty()
    }
}

/// A text is what it reads: the key of what is counted under a query.
impl crate::kept::Source for &Meant {
    type Key = String;

    fn key(&self) -> String {
        self.text.clone()
    }
}

/// Why a form makes no query: the input whose text the search refuses,
/// and the search's own error, its words and its readings (C143, a
/// shared text speaks the request's words).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Refusal {
    pub input: String,
    pub error: LanguageError,
}

/// What `texts` mean (the module doc).
///
/// Each line with a text adds its terms, in the table's order: a
/// [`Asks::Words`] line one term, any of its fields holding the text,
/// trimmed; a [`Asks::Numbers`] line a term for each part whose text
/// [`number`] reads, `#` written as [`digits`]; a [`Asks::Together`]
/// line one call holding those terms; a ticked [`Asks::Ticked`] its
/// term; an [`Asks::OneOf`] its choice's, a value that is no choice a
/// fault; the [`Asks::Query`] line the tree its text parses to. Each
/// term is parsed by the search (`acquisition_search::parse`) and the
/// trees are joined: none, the empty query; one, itself; more, an and of
/// them in order, the query box's tree one child whatever it holds
/// (nothing reordered or flattened, the search's invariant 1). The
/// joined tree is bound (`acquisition_search::bind`) and [`Meant`] holds
/// the text the search prints of it.
///
/// A text the search refuses is a [`Refusal`] naming its input: the
/// query box's where its text does not parse or bind
/// (`acquisition_search::parse_query`, whose readings a person is
/// shown), or where the whole does not bind though each part does (the
/// depth bound). No row of the table can be refused: the table's test
/// holds every term to bind.
pub fn fold(texts: &Texts) -> Folded {
    let mut faults = Vec::new();
    let mut trees = Vec::new();
    let mut refused = None;
    for line in LINES {
        match terms(line, texts, &mut faults) {
            Ok(made) => trees.extend(made),
            Err(refusal) => {
                refused.get_or_insert(refusal);
            }
        }
    }
    let meant = match refused {
        Some(refusal) => Err(refusal),
        None => joined(trees),
    };
    Folded { faults, meant }
}

/// What a choice that is none of its list's is told.
const NO_CHOICE: &str = "one of the list's choices";

/// The trees `line` adds of its texts, in its parts' order: each fault
/// told in `faults`, and the first text the search refuses the line's
/// refusal.
fn terms(
    line: &'static Line,
    texts: &Texts,
    faults: &mut Vec<Fault>,
) -> Result<Vec<Node>, Refusal> {
    let text = |input: &str| texts.get(input).trim().to_string();
    match &line.asks {
        Asks::Words(fields) => {
            let words = text(line.name);
            if words.is_empty() {
                return Ok(Vec::new());
            }
            let mut any: Vec<Node> = fields
                .iter()
                .map(|field| Node::Test {
                    field: (*field).to_string(),
                    op: Op::Contains,
                    value: Value::Text(words.clone()),
                })
                .collect();
            Ok(vec![match any.len() {
                1 => any.remove(0),
                _ => Node::Any(any),
            }])
        }
        Asks::Numbers(parts) => numbered(line, parts, texts, faults)?
            .into_iter()
            .map(|(input, term)| term_tree(&input, &term))
            .collect(),
        Asks::Together(call, parts) => {
            let held: Vec<String> = numbered(line, parts, texts, faults)?
                .into_iter()
                .map(|(_, term)| term)
                .collect();
            if held.is_empty() {
                return Ok(Vec::new());
            }
            Ok(vec![term_tree(
                line.name,
                &format!("{call}({})", held.join(" ")),
            )?])
        }
        Asks::Ticked(term) => match text(line.name).is_empty() {
            true => Ok(Vec::new()),
            false => Ok(vec![term_tree(line.name, term)?]),
        },
        Asks::OneOf(choices) => {
            let value = text(line.name);
            match choices.iter().find(|choice| choice.value == value) {
                Some(choice) if choice.term.is_empty() => Ok(Vec::new()),
                Some(choice) => Ok(vec![term_tree(line.name, choice.term)?]),
                None if value.is_empty() => Ok(Vec::new()),
                None => {
                    faults.push(Fault {
                        input: line.name.to_string(),
                        words: NO_CHOICE,
                    });
                    Ok(Vec::new())
                }
            }
        }
        Asks::Query => {
            let typed = texts.get(line.name);
            if typed.trim().is_empty() {
                return Ok(Vec::new());
            }
            match acquisition_search::parse_query(typed) {
                Ok(query) => Ok(vec![query.tree().clone()]),
                Err(error) => Err(Refusal {
                    input: line.name.to_string(),
                    error,
                }),
            }
        }
    }
}

/// Each part of a line of numbers whose text reads a number, with its
/// input's name and its term, `#` written as [`digits`]; a text that
/// reads none told in `faults`.
fn numbered(
    line: &'static Line,
    parts: &'static [Part],
    texts: &Texts,
    faults: &mut Vec<Fault>,
) -> Result<Vec<(String, String)>, Refusal> {
    let mut held = Vec::new();
    for part in parts {
        let input = format!("{}.{}", line.name, part.part);
        match number(texts.get(&input), part.whole) {
            Ok(None) => {}
            Ok(Some(n)) => held.push((input, part.term.replace('#', &digits(n)))),
            Err(words) => faults.push(Fault { input, words }),
        }
    }
    Ok(held)
}

/// A row's term, as the search parses it: a term no row can be refused
/// (the table's test), and one that is would be its input's refusal.
fn term_tree(input: &str, term: &str) -> Result<Node, Refusal> {
    acquisition_search::parse(term).map_err(|error| Refusal {
        input: input.to_string(),
        error,
    })
}

/// The lines' trees as one query, bound: none, the empty query; one,
/// itself; more, an and of them in order. A whole the search does not
/// bind (the depth bound) is the query box's refusal.
fn joined(mut trees: Vec<Node>) -> Result<Meant, Refusal> {
    let root = match trees.len() {
        1 => trees.remove(0),
        _ => Node::All(trees),
    };
    match acquisition_search::bind(&root) {
        Ok(_) => Ok(Meant {
            text: acquisition_search::print(&root),
        }),
        Err(error) => Err(Refusal {
            input: query_box().to_string(),
            error,
        }),
    }
}

/// The query box's input, which a whole that does not bind is refused
/// at: the name of the table's [`Asks::Query`] row.
fn query_box() -> &'static str {
    LINES
        .iter()
        .find(|line| matches!(line.asks, Asks::Query))
        .map_or("", |line| line.name)
}

/// What a number input that reads no number is told.
pub const NO_NUMBER: &str =
    "a single number: 5, -3, 2.5 or 2,5 (1,000 is not read: it could mean a thousand or one)";
/// What a count that is no whole number is told.
pub const NO_WHOLE: &str = "a whole number: 0, 1, 2";

/// A number input's text read as the C++ app's form reads one
/// (the user guide's page on searching, at `acquisition-qt@da7b3cd4`, "Filters",
/// as claims): blank, nothing; else one number with a point or a comma as
/// its decimal separator, spaces around it allowed and an exponent read
/// (`1e3` is 1000); a comma before exactly three digits is no number,
/// since it could mean a thousand or one; under `whole`, a number with a
/// fraction is none. What is no number is told what the input takes.
pub fn number(text: &str, whole: bool) -> Result<Option<Number>, &'static str> {
    let no = if whole { NO_WHOLE } else { NO_NUMBER };
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    if !text
        .chars()
        .all(|c| c.is_ascii_digit() || "+-.,eE".contains(c))
    {
        return Err(no);
    }
    if let Some((_, after)) = text.split_once(',')
        && (after.contains(',') || (after.len() == 3 && after.chars().all(|c| c.is_ascii_digit())))
    {
        return Err(no);
    }
    match text.replace(',', ".").parse::<f64>() {
        Ok(read) if read.is_finite() && !(whole && read.fract() != 0.0) => {
            Ok(Some(Number::from_f64(read)))
        }
        _ => Err(no),
    }
}

/// A number as a term's text holds it: the digits the search's parser
/// reads back as the same number.
pub fn digits(number: Number) -> String {
    match number {
        Number::Int(whole) => whole.to_string(),
        Number::Float(real) => real.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use acquisition_search::Number;

    use super::{LINES, NO_NUMBER, NO_WHOLE, Texts, digits, input, number};

    #[test]
    fn a_number_input_reads_one_number_and_tells_what_it_takes_of_anything_else() {
        let read = |text: &str| number(text, false);
        for (text, is) in [
            ("5", Number::Int(5)),
            ("-3", Number::Int(-3)),
            ("2.5", Number::Float(2.5)),
            ("2,5", Number::Float(2.5)),
            ("  7 ", Number::Int(7)),
            ("1e3", Number::Int(1000)),
            ("1000", Number::Int(1000)),
            ("1.0", Number::Int(1)),
            ("1,0000", Number::Int(1)),
        ] {
            assert_eq!(read(text), Ok(Some(is)), "{text:?}");
        }
        for text in ["", "   "] {
            assert_eq!(read(text), Ok(None), "{text:?}");
        }
        for text in [
            "1,000", "5%", "abc", "1,2,3", "inf", "nan", "1e999", "-", "2 5",
        ] {
            assert_eq!(read(text), Err(NO_NUMBER), "{text:?}");
        }
        assert_eq!(number("2", true), Ok(Some(Number::Int(2))));
        assert_eq!(number("2.5", true), Err(NO_WHOLE));
        assert_eq!(number("x", true), Err(NO_WHOLE));
    }

    #[test]
    fn a_number_is_written_as_digits_the_search_reads_back_as_it() {
        for n in [
            Number::Int(0),
            Number::Int(-3),
            Number::Float(2.5),
            Number::Float(-0.25),
        ] {
            let text = format!("ilvl>={}", digits(n));
            let tree = acquisition_search::parse(&text).unwrap();
            assert_eq!(acquisition_search::print(&tree), text);
        }
    }

    #[test]
    fn every_input_of_the_form_has_one_name_and_the_texts_hold_no_other() {
        let mut names: Vec<String> = LINES
            .iter()
            .flat_map(|line| line.inputs())
            .map(|i| i.name)
            .collect();
        let all = names.len();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), all, "an input's name is its own");
        assert!(input("quality.min").is_some() && input("quality").is_none());

        let mut texts = Texts::default();
        assert!(texts.set("quality.min", " 5"));
        assert!(!texts.set("no_such_input", "5"));
        assert_eq!(texts.get("quality.min"), " 5", "a text is held as typed");
        assert_eq!(texts.iter().count(), 1);
        assert!(texts.set("quality.min", "  "));
        assert_eq!(texts, Texts::default(), "a blank text is no text");

        // each group's lines stand together, so a heading is carried once
        let mut groups: Vec<super::Group> = Vec::new();
        for line in LINES {
            if groups.last() != Some(&line.group) {
                assert!(
                    !groups.contains(&line.group),
                    "{:?}'s lines stand apart at {}",
                    line.group,
                    line.name
                );
                groups.push(line.group);
            }
        }
    }
}
