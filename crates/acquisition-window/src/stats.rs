//! The stat lines a person adds: groups of the trade site's kinds, each
//! holding the stats picked into it.
//!
//! **A line has a name of its own.** Every group and every stat has a
//! [`Key`], made as the line is added from the one count its search
//! keeps ([`Stats`]) and never made again, whatever is removed
//! meanwhile. An input of a line is `<key>.<part>`, so its text lies in
//! the search's texts like any other ([`crate::form::Texts`]) and an
//! edit that names a line reaches that line or none: never the line that
//! stands where a removed one stood. A key is digits alone, which no
//! name of the form's own tables begins with (the form's test), so a
//! name is never two things.
//!
//! **Nothing here says what a kind means.** The kinds offered are the
//! window's words for the group types the search's catalogue runs
//! ([`KINDS`], held to the catalogue by a test). A line's parts are the
//! keys the trade translation takes for its group's kind
//! (`translate::group_value_keys`, `translate::stat_value_keys`), less
//! a key whose own catalogue row does not run. The fold writes the
//! groups as the site's `stats` ([`Stats::site`]) and the translation
//! says what they mean and what each line is told
//! ([`crate::form::fold`]). Each part is drawn as a number's box and
//! read as one, as a site line's number box is (`form::read`): a text
//! that is no number the search reads is a slip, which stops the
//! search.
//!
//! **Every act leaves the lines true to their tables.** A group is of a
//! kind of [`KINDS`] and a stat is one the vocabulary offers
//! ([`offered`]): the four mutators add nothing else, and an address is
//! read through the same two tests (`Stats::read`).

use acquisition_search::trade::catalogue;
use acquisition_search::trade::translate::{group_value_keys, stat_value_keys};
use acquisition_search::trade::vocabulary::{self, Entry};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as Json, json};

use crate::form::{Refusal, Takes, Texts, read};

/// What the address and a click on its heading name the stat section
/// by: no group of the form's own has this id (the form's test).
pub const SECTION: &str = "stats";

/// The stat section's heading.
pub const SECTION_TITLE: &str = "Stat Filters";

/// The kinds a group may be, in the order offered: the site's word for
/// the group type, as its query spells it, and the words drawn. A test
/// holds the kinds to the catalogue's `stats.<kind>` rows that run.
pub static KINDS: &[(&str, &str)] = &[
    ("and", "And"),
    ("not", "Not"),
    ("if", "If"),
    ("count", "Count"),
    ("weight", "Weighted Sum"),
    ("weight2", "Weighted Sum v2"),
];

/// The kind a group made to hold a stat added to no group is of.
const HOLDS_A_PICK: &str = "and";

/// The kind of [`KINDS`] spelled `kind`.
fn kind_of(kind: &str) -> Option<&'static str> {
    KINDS.iter().map(|(k, _)| *k).find(|k| *k == kind)
}

/// The catalogue's row for a key of a stat filter's value, where it has
/// one: `stats.filter.<part>`.
fn runs(part: &str) -> bool {
    catalogue::catalogue()
        .ok()
        .and_then(|rows| rows.row(&format!("stats.filter.{part}")))
        .is_none_or(|row| row.disposition.runs())
}

/// The parts of a group of `kind`: the keys its own value takes.
pub fn group_parts(kind: &str) -> impl Iterator<Item = &'static str> {
    group_value_keys(kind).iter().copied()
}

/// The parts of a stat in a group of `kind`: the keys its value takes,
/// less any whose catalogue row does not run.
pub fn stat_parts(kind: &str) -> impl Iterator<Item = &'static str> {
    stat_value_keys(kind)
        .iter()
        .copied()
        .filter(|part| runs(part))
}

/// Whether a stat may be added: the vocabulary has it, and a filter of
/// it runs alone or with a bound. One that runs neither way could only
/// ever be told so.
pub fn runs_either_way(entry: &Entry) -> bool {
    entry.alone.runs() || entry.bounded.runs()
}

/// Each of `ids` the vocabulary offers ([`runs_either_way`]), as its
/// entry: none for one it lacks or does not offer, and none for all
/// where a table this build ships does not load.
pub fn offered(ids: &[&str]) -> Vec<Option<Entry>> {
    match vocabulary::entries(ids) {
        Ok(entries) => entries
            .into_iter()
            .map(|entry| entry.filter(runs_either_way))
            .collect(),
        Err(_) => ids.iter().map(|_| None).collect(),
    }
}

/// What a stat is drawn by: its texts as the site displays them, side by
/// side where it has several.
pub fn label(entry: &Entry) -> String {
    entry.texts.join(" / ")
}

/// A line's key: the count of keys its search had made as this one was
/// made, from 1. Written as its digits wherever a text names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Key(u32);

impl std::fmt::Display for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

/// One stat of a group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stat {
    key: Key,
    id: String,
}

impl Stat {
    pub fn key(&self) -> Key {
        self.key
    }

    /// The stat as the site's query names it: an id of the vocabulary.
    pub fn id(&self) -> &str {
        &self.id
    }
}

/// One group: a kind and its stats, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    key: Key,
    kind: &'static str,
    stats: Vec<Stat>,
}

impl Group {
    pub fn key(&self) -> Key {
        self.key
    }

    /// Its kind, as the site's query spells it.
    pub fn kind(&self) -> &'static str {
        self.kind
    }

    pub fn stats(&self) -> &[Stat] {
        &self.stats
    }
}

/// The name of the input `part` of the line `key`.
pub fn input_name(key: Key, part: &str) -> String {
    format!("{key}.{part}")
}

/// A search's stat groups, in order, and the count of keys it has made.
///
/// The count is state, not a reading of the groups held: after the last
/// line made is removed, only the count says its key was used, and the
/// next line takes the key after it. So an edit of a removed line that
/// reaches the window after another line was added names no line. A
/// count at the end of its number makes no further key
/// (`Stats::has_room`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stats {
    groups: Vec<Group>,
    made: u32,
}

impl Stats {
    pub fn groups(&self) -> &[Group] {
        &self.groups
    }

    /// Whether a group holds a stat: whether the lines can filter.
    pub fn holds_a_stat(&self) -> bool {
        self.groups.iter().any(|group| !group.stats.is_empty())
    }

    /// Whether the count has room for `keys` more. An act asks before
    /// it changes anything, for every key it will make: a search whose
    /// count stands at the end of its number makes no more lines, and
    /// so no key twice.
    fn has_room(&self, keys: u32) -> bool {
        self.made.checked_add(keys).is_some()
    }

    /// The next key: one this search has never made. The caller has
    /// asked [`Stats::has_room`] for it.
    fn key(&mut self) -> Key {
        self.made = self.made.saturating_add(1);
        Key(self.made)
    }

    /// A group of `kind` added, after the others. Whether it was: a
    /// kind that is none of [`KINDS`] adds nothing, and nothing is
    /// added where the count has no room for its key.
    pub(crate) fn add_group(&mut self, kind: &str) -> bool {
        let Some(kind) = kind_of(kind).filter(|_| self.has_room(1)) else {
            return false;
        };
        let key = self.key();
        self.groups.push(Group {
            key,
            kind,
            stats: Vec::new(),
        });
        true
    }

    /// The stat `id` added to the group whose key is written `group`,
    /// after its others; with no group named, to a group made to hold
    /// it, after the others. Whether it was: a stat the vocabulary does
    /// not offer ([`offered`]) and a key that is no group's add
    /// nothing, and make no key; nor is anything added where the count
    /// has no room for every key the act makes, the stat's and, with no
    /// group named, the group's.
    pub(crate) fn add_stat(&mut self, id: &str, group: Option<&str>) -> bool {
        let at = match group {
            Some(key) => match self.groups.iter().position(|g| g.key.to_string() == key) {
                Some(at) => Some(at),
                None => return false,
            },
            None => None,
        };
        let keys = if at.is_some() { 1 } else { 2 };
        if !self.has_room(keys) || offered(&[id]).first().is_none_or(Option::is_none) {
            return false;
        }
        let at = match at {
            Some(at) => at,
            None => {
                if !self.add_group(HOLDS_A_PICK) {
                    return false;
                }
                self.groups.len() - 1
            }
        };
        let key = self.key();
        self.groups[at].stats.push(Stat {
            key,
            id: id.to_string(),
        });
        true
    }

    /// The group whose key is written `group` is of `kind` from here
    /// on. Whether anything changed: a key that is no group's, a kind
    /// that is none of [`KINDS`] and the kind the group has change
    /// nothing.
    pub(crate) fn set_kind(&mut self, group: &str, kind: &str) -> bool {
        let Some(kind) = kind_of(kind) else {
            return false;
        };
        match self
            .groups
            .iter_mut()
            .find(|g| g.key.to_string() == group && g.kind != kind)
        {
            Some(group) => {
                group.kind = kind;
                true
            }
            None => false,
        }
    }

    /// The line whose key is written `line` removed: a group with its
    /// stats, or one stat. Whether one was.
    pub(crate) fn remove(&mut self, line: &str) -> bool {
        let before = self.lines();
        self.groups.retain(|group| group.key.to_string() != line);
        for group in &mut self.groups {
            group.stats.retain(|stat| stat.key.to_string() != line);
        }
        self.lines() != before
    }

    /// How many lines are held, groups and stats.
    fn lines(&self) -> usize {
        self.groups.iter().map(|g| 1 + g.stats.len()).sum()
    }

    /// Whether a line held has an input named `name`: `<key>.<part>`,
    /// the key a group's and the part one its kind takes
    /// ([`group_parts`]), or the key a stat's and the part one a stat of
    /// its group's kind takes ([`stat_parts`]).
    pub fn takes(&self, name: &str) -> bool {
        let Some((key, part)) = name.split_once('.') else {
            return false;
        };
        self.groups.iter().any(|group| {
            (group.key.to_string() == key && group_parts(group.kind).any(|p| p == part))
                || (group.stats.iter().any(|stat| stat.key.to_string() == key)
                    && stat_parts(group.kind).any(|p| p == part))
        })
    }

    /// The groups as the site's query writes its `stats`, with the keys
    /// of what was written and the first slip ([`Site`]).
    ///
    /// Every part of every line that holds a text is read as a number
    /// (`form::read`), in the order drawn: a group's own parts, then each
    /// of its stats'. A text that slips is written nowhere, and the
    /// first is the site's `slip`. The groups stand in order, and a
    /// group that holds no stat is left out: it asks nothing, though its
    /// texts are read. A group is its `type`, its `filters` and, where a
    /// part of its own holds a text that reads, its `value`; a stat is
    /// its `id` and, likewise, its `value`. No stat of a written group
    /// is left out, so only whole groups move the place a clause stands
    /// at.
    pub fn site(&self, texts: &Texts) -> Site {
        let mut slip = None;
        let mut value = |key: Key, parts: &mut dyn Iterator<Item = &'static str>| {
            let held: Map<String, Json> = parts
                .filter_map(|part| {
                    let name = input_name(key, part);
                    let text = texts.get(&name).trim();
                    if text.is_empty() {
                        return None;
                    }
                    match read(&name, &Takes::Number, text) {
                        Ok(value) => Some((part.to_string(), value)),
                        Err(slipped) => {
                            slip.get_or_insert(slipped);
                            None
                        }
                    }
                })
                .collect();
            (!held.is_empty()).then_some(Json::Object(held))
        };
        let mut site = Site::default();
        for group in &self.groups {
            let own = value(group.key, &mut group_parts(group.kind));
            let filters: Vec<Json> = group
                .stats
                .iter()
                .map(|stat| {
                    let mut filter = json!({ "id": stat.id });
                    if let Some(value) = value(stat.key, &mut stat_parts(group.kind)) {
                        filter["value"] = value;
                    }
                    filter
                })
                .collect();
            if group.stats.is_empty() {
                continue;
            }
            let mut written = json!({ "type": group.kind, "filters": filters });
            if let Some(own) = own {
                written["value"] = own;
            }
            site.groups.push(written);
            site.keys
                .push((group.key, group.stats.iter().map(|stat| stat.key).collect()));
        }
        site.slip = slip;
        site
    }

    /// The lines an address names. Total, as every read of an address
    /// is (`State::read`): a group of a kind that is none of [`KINDS`],
    /// a stat the vocabulary does not offer ([`offered`]), and a line
    /// whose key is nothing or another line's before it are dropped,
    /// and the count is at least the highest key held, so no line read
    /// from any address can be made a key twice.
    pub(crate) fn read(wire: Vec<WireGroup>, made: u32) -> Stats {
        let ids: Vec<&str> = wire
            .iter()
            .flat_map(|group| &group.stats)
            .map(|stat| stat.id.as_str())
            .collect();
        let mut offered = offered(&ids).into_iter();
        let mut seen = std::collections::BTreeSet::new();
        let mut fresh = |key: Key| key.0 > 0 && seen.insert(key);
        let mut groups = Vec::new();
        for group in wire {
            // every stat of the address takes its place in `offered`,
            // whatever becomes of its group
            let stats: Vec<(WireStat, bool)> = group
                .stats
                .into_iter()
                .map(|stat| (stat, offered.next().flatten().is_some()))
                .collect();
            let Some(kind) = kind_of(&group.kind).filter(|_| fresh(group.key)) else {
                continue;
            };
            groups.push(Group {
                key: group.key,
                kind,
                stats: stats
                    .into_iter()
                    .filter(|(stat, offered)| *offered && fresh(stat.key))
                    .map(|(stat, _)| Stat {
                        key: stat.key,
                        id: stat.id,
                    })
                    .collect(),
            });
        }
        let highest = seen.last().map_or(0, |key| key.0);
        Stats {
            groups,
            made: made.max(highest),
        }
    }

    /// The lines as an address holds them: [`Stats::read`] gives them
    /// back, equal.
    pub(crate) fn wire(&self) -> (Vec<WireGroup>, u32) {
        let groups = self
            .groups
            .iter()
            .map(|group| WireGroup {
                key: group.key,
                kind: group.kind.to_string(),
                stats: group
                    .stats
                    .iter()
                    .map(|stat| WireStat {
                        key: stat.key,
                        id: stat.id.clone(),
                    })
                    .collect(),
            })
            .collect();
        (groups, self.made)
    }
}

/// A search's stat groups as the site's query holds them, the key of
/// each line written, by its place, and the first text that slipped.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Site {
    /// The site's `stats`: empty where no group holds a stat.
    pub groups: Vec<Json>,
    /// Each group written, with its stats, in the order written.
    keys: Vec<(Key, Vec<Key>)>,
    /// The first input of a line, in the order drawn, whose text is no
    /// number the search reads: a slip, which stops the search.
    pub slip: Option<Refusal>,
}

impl Site {
    /// The key of the line a clause of the translation stands at: the
    /// group at `stats.<n>`, the stat at `stats.<n>.<m>`. None for any
    /// other place.
    pub fn line_at(&self, at: &str) -> Option<Key> {
        let mut places = at.strip_prefix("stats.")?.split('.');
        let (group, stats) = self.keys.get(places.next()?.parse::<usize>().ok()?)?;
        let key = match places.next() {
            None => *group,
            Some(m) => *stats.get(m.parse::<usize>().ok()?)?,
        };
        places.next().is_none().then_some(key)
    }
}

/// A group as an address holds it.
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct WireGroup {
    key: Key,
    kind: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    stats: Vec<WireStat>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct WireStat {
    key: Key,
    id: String,
}

#[cfg(test)]
mod tests {
    use acquisition_search::trade::catalogue::catalogue;

    use super::{KINDS, SECTION, Site, Stats, group_parts, stat_parts};
    use crate::form;

    /// The kinds offered are the group types the catalogue runs, in its
    /// order, read from it: a type it starts or stops running fails
    /// here until [`KINDS`] has a word for it, or has none.
    #[test]
    fn the_kinds_offered_are_the_group_types_the_catalogue_runs() {
        let runs: Vec<&str> = catalogue()
            .unwrap()
            .rows()
            .iter()
            .filter(|row| row.disposition.runs())
            .filter_map(|row| row.key.strip_prefix("stats."))
            .filter(|kind| !kind.contains('.'))
            .collect();
        let offered: Vec<&str> = KINDS.iter().map(|(kind, _)| *kind).collect();
        assert_eq!(offered, runs);
        assert!(runs.len() > 1, "the catalogue runs {runs:?}");
        assert!(KINDS.iter().all(|(_, words)| !words.trim().is_empty()));
    }

    /// A part is a key the translation takes, less one whose own row
    /// does not run: `option` is taken and not run, so no stat draws it,
    /// and a weight stands only in a weighted sum.
    #[test]
    fn a_lines_parts_are_the_keys_the_translation_takes_that_run() {
        let parts = |kind: &str| {
            (
                group_parts(kind).collect::<Vec<_>>(),
                stat_parts(kind).collect::<Vec<_>>(),
            )
        };
        assert_eq!(parts("and"), (vec![], vec!["min", "max"]));
        assert_eq!(parts("count"), (vec!["min", "max"], vec!["min", "max"]));
        assert_eq!(
            parts("weight"),
            (vec!["min", "max"], vec!["min", "max", "weight"])
        );
        assert!(
            acquisition_search::trade::translate::stat_value_keys("and").contains(&"option"),
            "the translation takes an option, which no row runs"
        );
    }

    /// The stat section and a line's key are no name of the form's own:
    /// no group of the form has the section's id, and no input or line
    /// of it begins with digits alone before its first dot, which is
    /// every key's shape. So a name is one thing.
    #[test]
    fn no_name_of_the_forms_own_is_a_stat_lines() {
        let digits = |name: &str| {
            let first = name.split('.').next().unwrap_or_default();
            !first.is_empty() && first.chars().all(|c| c.is_ascii_digit())
        };
        for group in form::groups() {
            assert_ne!(group.id, SECTION);
            for line in &group.lines {
                assert!(!digits(&line.name), "{}", line.name);
                for input in &line.inputs {
                    assert!(!digits(&input.name), "{}", input.name);
                }
            }
        }
        let mut stats = Stats::default();
        assert!(stats.add_group("count"));
        let key = stats.groups()[0].key().to_string();
        assert!(digits(&key) && digits(&format!("{key}.min")));
    }

    /// A search whose count stands at the end of its number makes no
    /// key twice: an act that needs a key the count has no room for
    /// changes nothing, a stat picked into no group among them, which
    /// needs two.
    #[test]
    fn an_act_the_count_has_no_room_for_changes_nothing() {
        const LIFE: &str = "explicit.stat_3299347043";
        let mut stats = Stats::read(Vec::new(), u32::MAX - 1);
        let before = stats.clone();
        assert!(!stats.add_stat(LIFE, None), "a group and a stat need two");
        assert_eq!(stats, before);
        assert!(stats.add_group("and"));
        let last = stats.groups()[0].key().to_string();
        assert_eq!(last, u32::MAX.to_string());
        let full = stats.clone();
        assert!(!stats.add_group("not"));
        assert!(!stats.add_stat(LIFE, Some(&last)));
        assert!(!stats.add_stat(LIFE, None));
        assert_eq!(stats, full);
        // what is held is still changed and removed
        assert!(stats.set_kind(&last, "count") && stats.remove(&last));
    }

    #[test]
    fn a_clause_is_told_at_the_line_written_at_its_place() {
        let none = Site::default();
        assert_eq!(none.line_at("stats.0"), None);
        for at in ["stats", "stats.", "stats.x", "misc_filters.quality", ""] {
            assert_eq!(none.line_at(at), None, "{at}");
        }
    }
}
