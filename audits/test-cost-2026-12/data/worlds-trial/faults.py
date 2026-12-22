#!/usr/bin/env python3
"""The worlds trial's planted faults: thirty-odd small changes to product
code, each chosen before anything was converted so that a test of the
sixteen in search's `acceptance.rs` or of the ten chosen in the CLI's
`seat_faults.rs` ought to catch it.

    python3 -I faults.py write            # one patch per fault, under faults/
    python3 -I faults.py run LOG.csv [ID...]   # plant each, run the tests, take it out

`write` makes each patch from the text it replaces, on a clean tree, and
fails where that text does not stand exactly once. `run` plants one with
`git apply`, runs both files' tests, writes a row naming what failed, and
takes it out with `git apply -R`: never two at once, never committed. A
fault that does not compile says so and counts as none.
"""
import csv, os, pathlib, re, subprocess, sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[3]
S, C, P, T = ('crates/acquisition-search/src/', 'crates/acquisition-cli/src/',
              'crates/acquisition-plan/src/', 'crates/acquisition-store/src/')

# id, what it breaks, the file, the text, the text in its place, who ought to catch it
FAULTS = [
 ('s01', "a selector's values are listed least carried first", S + 'answer.rs',
  'b.items.cmp(&a.items).then_with(|| a.value.cmp(&b.value))\n                        });\n                        // every pick',
  'a.items.cmp(&b.items).then_with(|| a.value.cmp(&b.value))\n                        });\n                        // every pick', 'oq1'),
 ('s02', "show prints the item's lines a second time, under the item", S + 'show.rs',
  'fields.shift_remove("lines");', 'fields.shift_remove("no_such_key");', 'oq2'),
 ('s03', "show does not say a veiled line's limit", S + 'show.rs',
  'limit: (line.source == "veiled").then_some(crate::describe::VEILED),',
  'limit: (line.source == "crafted").then_some(crate::describe::VEILED),', 'c102_s12'),
 ('s04', 'every socket is of the first link group', S + 'sockets.rs',
  'groups.iter_mut().find(|(g, _)| *g == group)', 'groups.iter_mut().find(|(g, _)| *g == group || true)', 'oq3'),
 ('s05', 'league no longer says it is not the league of origin', S + 'bind.rs',
  ': league of origin is not a fact the search holds"', '"', 'oq4'),
 ('s06', 'a class term shows its value under another name', S + 'eval.rs',
  'name: "class".to_string(),', 'name: "klass".to_string(),', 'oq4'),
 ('s07', '3.30\'s doubleCorrupted is no flag', S + 'derive.rs', '    "doubleCorrupted",\n', '', 'the_shapes_of_330'),
 ('s08', "a substash's item is not found by its tab's name", S + 'eval.rs',
  '            .chain(place.parent().and_then(|p| p.name))\n            .collect(),\n        Thing::TabType',
  '            .collect(),\n        Thing::TabType', 'oq7'),
 ('s09', 'a two-resistance line counts once in the total', 'crates/acquisition-search/reference/totals-v6.toml',
  None, None, 'aq2'),
 ('s10', "explain's two forced answers are swapped", S + 'answer.rs',
  'forced: [forced_true, forced_false],\n            }) = explained', 'forced: [forced_false, forced_true],\n            }) = explained', 'aq3'),
 ('s11', "the reason a near value is only offered is cut short", S + 'answer.rs',
  'is offered beside it as a suggestion with its own count, never as a match"', 'is offered beside it"', 'aq3'),
 ('s12', "a tab's id given to show is said to be unknown", S + 'show.rs', '"not_an_item",', '"item_not_found",', 'aq4'),
 ('s13', "an id term no longer finds a tab's pages' items by the tab", S + 'eval.rs',
  '                || place.id() == *id\n                || place.parent().is_some_and(|p| p.id == *id);',
  '                || place.id() == *id;', 'aq4'),
 ('s14', '--desc sorts as without it', S + 'answer.rs', 'true => by(x, y).reverse(),', 'true => by(x, y),', 'aq5'),
 ('s15', 'a line is said to be guessed at', S + 'describe.rs', 'which mods made it is not known and never guessed"',
  'which mods made it is worked out"', 'c102_s52'),
 ('s16', 'a removed item is not said to be removed', S + 'corpus.rs', 'removed_at: row.removed_at,', 'removed_at: None,', 'c100_show'),
 ('s17', 'an item with no sort value comes first', S + 'answer.rs',
  '|x, y| x.is_none().cmp(&y.is_none()),\n        |x, y| match (x, y) {\n            (Some(x), Some(y)) => x.cmp(y),',
  '|x, y| y.is_none().cmp(&x.is_none()),\n        |x, y| match (x, y) {\n            (Some(x), Some(y)) => x.cmp(y),', 'oq5_leveling'),
 ('s18', 'a category term shows its value under another name', S + 'eval.rs',
  'name: crate::category::FIELD.to_string(),', 'name: "kind".to_string(),', 'oq5_by_category'),
 ('s19', 'a priced row no longer says whose price it is', S + 'price.rs',
  '        value("price.side", serde_json::Value::from(price.side)),\n', '', 'oq6'),
 ('c01', 'the refusal of a wrong league names no way on', P + 'pricing.rs',
  'the facts hold it in {places}: `league` reads it there', 'the facts hold it in {places}', 'a_price_target'),
 ('c02', 'a target held in one other league is read in Standard', P + 'pricing.rs', None, None, 'a_price_target'),
 ('c03', "another league's row is counted as naming nothing", P + 'listing.rs',
  'if elsewhere(&row.from)? {', 'if elsewhere(&row.from)? && false {', 'another_leagues'),
 ('c04', 'auth status does not say how to log in again', C + 'store_cmd.rs',
  '"not persisted — `acq auth` logs in again"', '"not persisted"', 'auth_status'),
 ('c05', 'auth status --json turns persisted round', C + 'store_cmd.rs',
  'json!({ "username": e.username, "persisted": e.persisted,', 'json!({ "username": e.username, "persisted": !e.persisted,', 'auth_status'),
 ('c06', 'the line that lists the rest forgets --never-fetched', C + 'store_cmd.rs',
  '            if selection.never_fetched {\n', '            if selection.never_fetched && false {\n', 'tabs_lists'),
 ('c07', 'an unpriced item no longer says that nothing applies', P + 'listing.rs',
  'None => "nothing applies".into(),', 'None => "none".into(),', 'shows_price'),
 ('c08', 'one never-fetched location is not said under the total', S + 'words.rs',
  '        1 => Some("1 location was never fetched: nothing here says what it holds".to_string()),\n', '        1 => None,\n', 'every_total'),
 ('c09', 'one other league with never-fetched tabs is not counted', C + 'search_cmd.rs',
  'if pointer.other_leagues > 0 {', 'if pointer.other_leagues > 1 {', 'the_tabs_pointer'),
 ('c10', 'the tabs pointer ignores the league the query names', S + 'answer.rs',
  '.filter(|l| !among(l, true) && (!named || among(l, false)));', '.filter(|l| !among(l, true) && (!named || !among(l, true)));', 'the_tabs_pointer'),
 ('c11', "the total's one fetch is said as two", S + 'words.rs',
  'if span.oldest_fetch_location == span.newest_fetch_location {', 'if span.oldest_fetch_location != span.newest_fetch_location {', 'a_rows_place'),
 ('c12', 'a tab no listing named is said to be not public', C + 'price_cmd.rs',
  'Ok(format!("not known whether public: {}", why.words()))', 'Ok(format!("not public: {}", why.words()))', 'price_text'),
 ('c13', "a note in a tab no listing named is residue", P + 'listing.rs',
  '                Some(false) => side.residue = true,\n                None => {}\n            }\n        }\n        side.note = ',
  '                Some(false) => side.residue = true,\n                None => side.residue = true,\n            }\n        }\n        side.note = ', 'price_text'),
 ('c14', 'the tab count does not say what it counts', C + 'store_cmd.rs',
  'tabs {} (every realm and league)  items', 'tabs {}  items', 'store_status'),
 ('c15', "the latest league list's count is one too many", T + 'lib.rs',
  'count: latest.as_ref().map(|l| l.ids.len()),', 'count: latest.as_ref().map(|l| l.ids.len() + 1),', 'store_status'),
]

# the ten chosen in seat_faults.rs, by the rule in the handoff
TEN = '''a_price_target_outside_standard_reads_back_as_its_set_printed
another_leagues_price_row_is_never_counted_as_naming_nothing
auth_status_with_no_daemon_says_what_a_daemon_would_restore
tabs_lists_the_never_fetched_of_one_type
shows_price_line_says_why_none
every_total_says_what_was_never_fetched_not_a_zeros_alone
the_tabs_pointer_names_the_league_its_never_fetched_tabs_are_in
a_rows_place_says_how_long_ago_its_location_was_fetched
price_text_in_a_tab_no_listing_was_received_for_is_no_residue
store_status_says_what_its_league_and_tab_counts_count'''.split()


def git(*args):
    subprocess.run(['git', *args], cwd=ROOT, check=True)


def edited(fault, text):
    fid, _, _, old, new, _ = fault
    if fid == 's09':
        at = text.index('name = "total_res"')
        at = text.index('"#% to Fire and Cold Resistances", slot = "arg1", weight = 2', at)
        return text[:at] + text[at:].replace('weight = 2', 'weight = 1', 1)
    if fid == 'c02':
        old = '[(realm, league)] => (*realm, league.clone()),\n            [] => ('
        new = '[(realm, league)] => (*realm, if league.is_empty() { league.clone() } else { "Standard".into() }),\n            [] => ('
    assert text.count(old) == 1, f'{fid}: its text stands {text.count(old)} times'
    return text.replace(old, new)


def write():
    git('diff', '--quiet', '--', 'crates')
    (HERE / 'faults').mkdir(exist_ok=True)
    for fault in FAULTS:
        path = ROOT / fault[2]
        text = path.read_text()
        path.write_text(edited(fault, text))
        patch = subprocess.run(['git', 'diff', '--', fault[2]], cwd=ROOT, capture_output=True, text=True).stdout
        path.write_text(text)
        (HERE / 'faults' / f'{fault[0]}.patch').write_text(patch)


SUITES = [('acquisition-search', 'test(/^(acceptance|cases)::/)'),
          ('acquisition-cli', 'test(/^cases::/) | ' + ' | '.join(f'test(={"seat_faults::" + n})' for n in TEN))]


def run(log, only):
    env = dict(os.environ, CARGO_TERM_COLOR='never')
    # `acqd` is no part of either suite; the CLI's tests ask that it stands
    with open(log, 'a', newline='') as f:
        out = csv.writer(f)
        for fid, what, _, _, _, meant in FAULTS:
            if only and fid not in only:
                continue
            patch = str(HERE / 'faults' / f'{fid}.patch')
            git('apply', patch)
            try:
                failed, broken = [], ''
                for crate, tests in SUITES:
                    r = subprocess.run(['cargo', 'nextest', 'run', '-p', crate, '--no-tests', 'pass', '-E', tests],
                                       cwd=ROOT, env=env, capture_output=True, text=True)
                    said = r.stdout + r.stderr
                    # read before a fault is called caught: a full disk fails a test too
                    kept = pathlib.Path(log).with_suffix('') / f'{fid}.{crate}.log'
                    kept.parent.mkdir(parents=True, exist_ok=True)
                    kept.write_text(said)
                    if 'could not compile' in said:
                        broken = 'does not compile'
                    names = re.findall(r'^\s*FAIL \[.*?\]\s+(?:\(\s*\d+/\d+\)\s+)?\S+ (\S+)', said, re.M)
                    # a runner's failure is its rows', which nextest indents
                    rows = re.findall(r'^\s*FAILED ROW (\S+)', said, re.M)
                    failed += sorted(set(rows) | {n.split('::')[-1] for n in names if not (rows and n.startswith('cases::'))})
            finally:
                git('apply', '-R', patch)
            out.writerow([fid, what, meant, broken or ('caught' if failed else 'MISSED'), ' '.join(failed)])
            f.flush()
            print(fid, broken or failed, flush=True)


if __name__ == '__main__':
    if sys.argv[1] == 'write':
        write()
    else:
        run(sys.argv[2], sys.argv[3:])
