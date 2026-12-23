#!/usr/bin/env python3
"""bothy — a linter and reader for a markdown decision registry.

    python3 -I tools/bothy.py check                 lint the registry; exit 1 on a fault
    python3 -I tools/bothy.py list [decisions|retired|parks] [--area NAME]   the index: each headline whole
    python3 -I tools/bothy.py show C<n>             one entry or retired line, what it cites, what cites it, where code holds it
    python3 -I tools/bothy.py pack --area store     what to read before touching an area
    python3 -I tools/bothy.py pack --path FILE...    the rulings the files cite, first, each once
    python3 -I tools/bothy.py --root DIR ...        the tree to read (default: the script's parent directory)

The registry is the root file, `AGENTS.md` (the one file every session
loads), and `decisions/<area>.md`, one file per area: its rulings, then
"Not doing", then "Retired". From the root this script reads "What Acquisition is"
(the orientation), "Invariants" (numbered items, each to the next),
"Cross-cutting rulings" (the entries every area must know) and
"Principles": three bullets, each ending with the `P<n>` ids it folds,
so a citation of P3 resolves to the bullet that carries it. The areas
are the files under `decisions/`; there is no index to keep. This
script reads that grammar and never writes.

The entry rule. An entry is one bullet,
`- **C<n> — title.** ruling. *Why:* one sentence. *Pinned:* the test or check that holds it.`

1. Plain declaratives: a subject, a verb, one idea per sentence.
2. One *Why:*, the reason and nothing else.
3. *Pinned:* names the file and the test name, prefix or table row's
   label that holds the property; a file alone serves where no one
   name does, and a ruling nothing holds says `nothing yet`. There is no
   *Details:* (`show` lists where the code names the id) and no
   *Evidence:* (a claim is cited in the ruling or the *Why:* with its
   gloss).
4. A gloss of two to five words on every cited id, the first time it
   appears in the entry: `C53 (three output levels)`. The gloss helps
   the reader and binds nothing.
5. No history: no date, no commit, no owner's quote in any form (his
   words, or him named as the source: "(the owner, #166)", "Under the
   owner's word."), no "Decided", "Ruled", "Amended" or "Kept", no seat
   call number, no measurement, no note citation. `git log -S'C<n>'` and the commit messages hold
   it, and docs-check refuses the markers. A ruling whose build waits
   says `Unbuilt` and names its issue.
6. A shape, held by `check`, never a size. The headline (the bold
   sentence after the id) states the rule whole in at most 160 bytes.
   The headline and the ruling together are at most six clauses. A
   clause is counted on the text before *Why:*, each code span read as
   one word and parenthesised text left out, split at `. ` or `; ` and
   at a final `.` or `;`. An entry that needs more carries mechanism,
   which stands in the code's doc comment, or is two rulings, and the
   second takes a new id: C192 (a property, its mechanism at the code)
   says both.
7. *Pinned:* names at most three files, and every name it ticks
   exists. A ticked token with a `/` or a file extension is a path, a
   file or a directory, written as the registry writes one: from the
   tree, from `crates/`, from one crate, or a bare file name that a
   file under `crates/`, `tools/` or `.github/` carries. Any other
   ticked token occurs in a file the same *Pinned:* names, or under a
   directory it names, as written or by its last `::` segment, so a
   prefix is written `c35_`; where no file is named, it occurs under
   `crates/`, `tools/` or `.github/`. Past three holders, keep a
   structural check, then the test at the lowest crate that holds the
   property, then a test whose name carries the id; `show` lists the
   rest.
8. `decisions/shape-baseline.tsv` is the entries that were over a limit
   of rule 6 when `check` first held the shape, one row each: id,
   headline bytes, clauses, tab-separated. The file only shrinks. A row
   lets its entry stay as far over a limit as the row says and no
   further; where a row's number is within the limit, the limit holds.
   An entry with no row meets both limits, so no row is ever added. A
   row whose entry now meets both is stale and is removed.
9. Who writes and amends an entry, and which changes wait for the
   owner, is C170 (who decides). Its *Pinned:* is kept true by whoever
   moves a holder: a pin follows its holder and is no reason to keep a
   test, so a session that folds, renames or retires a pinned test
   writes the new holder here in the same commit, under C154 (the
   retirement line) where a test goes.

The invariants are held like entries: each numbered item of `AGENTS.md`
carries one *Pinned:*, under rule 7. An invariant's words are the
owner's; its *Pinned:* follows its holder as an entry's does, and the
session that moves it names the move in its close.

The not-doing rule. "Not doing" at the foot of an area file is one
bullet per thing someone would propose and the project declines:
`- <item>: not until <trigger>.`, or `- <item>: refused …` for what no
trigger reopens. The backlog is GitHub issues, never this list.

The retired rule. An entry whose property a hook, a check or a test
holds retires to one line under "Retired", the last section of its area
file, `- **C<n> — the headline as it stood.** *Held by:* <files>.`, each
file ticked. It carries no ruling and no *Why:*: the reason, and any
clause the holder's own words did not say, moves to a comment under the
id at each file *Held by:* names, and the commit that retires it carries
the retirement line, `retired C<n>; held by <Y>`. *Held by:* holds
ticked paths alone, each a file, from the tree, outside the registry,
that cites the id. A retired id stays known: a citation of it resolves,
`show` prints its line and where it is cited, `list` marks it, and it is
never reused, so the next id is one more than the highest of entries and
retired lines together. An id is entered or retired, never both. `pack`
prints no retired line, whose rule is the comment at each holder: it
names the id, its area, the files given that cite it and its holders.

`pack --path` takes one file or several, and prints the entries any of
them cites by id, whole and once, then the headlines of the other
entries of each area they fall in, once, then each area's "Not doing".
Neither `pack` form repeats `AGENTS.md`, which every session has
loaded, and each ends with a line saying its own size in bytes. It
routes a file by the `decisions/<area>.md` its module doc names near
the top; a file that names none is routed by the area intros
with a ticked token its path ends with, whole path components, or one
whose first component is its crate, so a crate in an intro routes
every unrouted file of that crate there (plans' intro names `kinds.rs`
bare for that reason). A token ending with the file's name is
not one: `search/README.md` names no other `README.md`. A root
file the workspace reads, a `.toml` or `.lock` at the root that nothing
routes, reaches every member `Cargo.toml` lists, and is routed to the
areas their entry files name. A file nothing routes is answered, not
refused: the answer says no area governs it and names the areas of the
rulings it cites, or says that it cites none. Only a file that does not
exist is refused.

`check` holds what `tools/docs-check.sh` does not: a cross-reference
inside the registry resolves; an entry has its *Why:* and its *Pinned:* and no
*Details:* or *Evidence:*; an entry keeps its shape or stays within its
baseline row; a *Pinned:*, an entry's or an invariant's, names at most
three files and only names that exist; a not-doing line states its
trigger or its refusal and is not struck through; a retired line keeps
its form, and each file it names exists and cites its id; a path the registry
names exists; a module doc that names an area names one that exists;
a file under a crate's `src` has an area to be routed to.
docs-check keeps the history markers, the citations from code, the
uncited ids and the count of cross-cutting rulings. The two do not
overlap; a fault has one reporter.

Faults print as `FAIL  <kind>  <file>:<line>  <what is wrong and what to do>`.
Notes print as `note  ...` and never fail. Standard library only.
`tools/bothy-breakers.sh` proves each refusal on a fixture; run it when
a check is added here.
"""
import argparse
import glob
import os
import re
import sys
import tomllib
from collections import defaultdict

DEC_RE = re.compile(r"^- \*\*(C\d+)\s+—\s+(.*?)\*\*\s*(.*)$")
DEC_START = re.compile(r"^- \*\*C\d")
PRIN_RE = re.compile(r"^- \*\*(.+?)\*\*\s*(.*)$")
PRIN_IDS = re.compile(r"\(((?:P\d+)(?:,\s*P\d+)*)\)\.?\s*$")
INV_RE = re.compile(r"^(\d+)\. \S")
ROOT = "AGENTS.md"
ID_RE = re.compile(r"\b([CP])(\d+)\b")
MARKER_RE = re.compile(r"\*(Why|Details|Pinned|Evidence):\*")
NOT_DOING_RE = re.compile(r"^(.+?):\s+(not until|refused)\b\s*(.*)$")
NOT_DOING = "Not doing"
RETIRED = "Retired"
RETIRED_RE = re.compile(r"^- \*\*(C\d+)\s+—\s+(.*?)\*\*\s*\*Held by:\*\s*(.*)$")
RETIRED_FORM = "`- **C<n> — the headline as it stood.** *Held by:* `<file>`, …`"
HELD_RE = re.compile(r"`[^`]+`(?:,\s*`[^`]+`)*\.")   # a *Held by:* is ticked paths alone
TICK_RE = re.compile(r"`([^`\s]+)`")
# A path the registry names: has a `/`, and its last component has a file
# extension or its first component is a directory of the tree. Not an API
# route (`/profile`), not a key shape (`wanted/lot`), and not history
# (`spikes/rust-playground/search/BUILD-PLAN.md` at `453a4429`).
PATH_EXT = re.compile(r"\.(rs|md|sh|py|sql|json|toml|csv|txt)$")
HISTORY = re.compile(r"` at `[0-9a-f]{7,}`")
MODDOC_AREA = re.compile(r"decisions/(\w+)\.md")
# The entry's shape (the entry rule, 6 to 8). A *Pinned:* is read with its
# own two patterns: a ticked token there may hold a space (a table row's
# name), and a file is any token with a `/` or one of these extensions.
HEAD_LIMIT = 160
CLAUSE_LIMIT = 6
PIN_FILES = 3
BASELINE = "decisions/shape-baseline.tsv"
PIN_TICK = re.compile(r"`([^`]+)`")
PIN_PATH = re.compile(r"/|\.(rs|sh|py|toml|yml|yaml|md|txt|tsv|json)$")
SEARCHED = ("crates", "tools", ".github")
CODE_EXT = (".rs", ".sh", ".py", ".sql", ".toml", ".cases", ".world")


class Registry:
    def __init__(self, root):
        self.root = root
        self.faults = []      # (kind, file, line, message)
        self.notes = []
        self.decisions = {}   # id -> dict
        self.order = []       # ids in file order
        self.parks = []       # the not-doing lines, each a dict
        self.retired = {}     # id -> the retired line, a dict
        self.principles = {}  # P<n> -> the bullet that carries it
        self.invariants = []  # (n, text: the item's lines, the line it starts on)
        self.areas = {}       # area -> {file, title, intro, sections: [(heading, line)], park_heading}
        self.orientation = ""
        self.cross_heading = ""
        self._read_root()
        for name in sorted(os.listdir(self.path("decisions"))) if os.path.isdir(self.path("decisions")) else []:
            if name.endswith(".md"):
                self._read_area(name[:-3])
        self.code = None
        self.searched = None  # every file under SEARCHED, walked once
        self._text = {}       # a file's text, read once

    def path(self, rel):
        return os.path.join(self.root, rel)

    def rel(self, path):
        """A path's one name here: from the tree's root, with `/` between its
        components whatever the platform or the caller wrote. Every path a
        caller gives or a walk finds is named by this and nothing else, so
        what reads a name may split it on `/`. The caller's separators go
        first, so that `.` and `..` between them resolve; the platform's
        own, which the resolving writes, go last."""
        full = os.path.abspath(self.path(path.replace("\\", "/")))
        return os.path.relpath(full, self.root).replace(os.sep, "/")

    def fail(self, kind, file, line, msg):
        self.faults.append((kind, file, line, msg))

    # ---- reading ---------------------------------------------------------
    def _lines(self, rel):
        with open(self.path(rel), encoding="utf-8") as fh:
            return [l.rstrip("\n") for l in fh]

    def _read_root(self):
        rel = ROOT
        if not os.path.exists(self.path(rel)):
            self.fail("missing", rel, 0, f"no {ROOT}: the registry starts there")
            return
        section = ""
        orient = []
        for n, line in enumerate(self._lines(rel), 1):
            if line.startswith("## "):
                section = line[3:]
                if section.startswith("Cross-cutting"):
                    self.cross_heading = line
                continue
            if section.startswith("What Acquisition is"):
                if line.strip():
                    orient.append(line)
                continue
            if section.startswith("Invariants"):
                if INV_RE.match(line):
                    self.invariants.append((int(line.split(".")[0]), line, n))
                elif line.startswith("   ") and line.strip() and self.invariants:
                    k, text, at = self.invariants[-1]
                    self.invariants[-1] = (k, text + "\n" + line, at)
                continue
            if section.startswith("Principles"):
                m = PRIN_RE.match(line)
                if m:
                    ids = PRIN_IDS.search(line)
                    if not ids:
                        self.fail("principle", rel, n, "a principle ends with the ids it folds, `(P1, P6).`; "
                                  "this one names none, so no citation can reach it")
                        continue
                    for pid in re.findall(r"P\d+", ids.group(1)):
                        self.principles[pid] = line[2:]
                continue
            self._entry(rel, "cross-cutting", n, line, section, False)
        self.orientation = "\n".join(orient)

    def _read_area(self, area):
        rel = f"decisions/{area}.md"
        lines = self._lines(rel)
        meta = {"file": rel, "title": "", "intro": "", "sections": [], "park_heading": "", "park_intro": ""}
        self.areas[area] = meta
        section = ""
        in_parked = in_retired = False
        for n, line in enumerate(lines, 1):
            if line.startswith("# ") and not meta["title"]:
                meta["title"] = line[2:]
                continue
            if line.startswith("## "):
                section = line[3:]
                in_parked = section.startswith(NOT_DOING)
                in_retired = section == RETIRED   # as docs-check reads it: the heading exactly
                if in_parked:
                    meta["park_heading"] = line
                elif not in_retired:
                    meta["sections"].append((line, n))
                continue
            if not section and line.strip() and not meta["intro"]:
                meta["intro"] = line
            if in_parked and not line.startswith("- ") and line.strip() and not meta["park_intro"]:
                meta["park_intro"] = line
            if in_retired:
                self._retired(rel, area, n, line)
                continue
            self._entry(rel, area, n, line, section, in_parked)

    def _retired(self, rel, area, n, line):
        if not line.startswith("- "):
            return
        m = RETIRED_RE.match(line)
        if not m:
            self.fail("retired", rel, n, f"a line under \"{RETIRED}\" is {RETIRED_FORM}, the headline and its holders alone; "
                      "the ruling and its *Why:* move to a comment under the id at each holder")
            return
        cid, title, held = m.group(1), m.group(2), m.group(3)
        if not HELD_RE.fullmatch(held.strip()):
            self.fail("retired", rel, n, f"{cid}'s *Held by:* is ticked paths alone, `<file>`, `<file>`, ending in a full stop; "
                      "tick each holder's path, and move any other words to a comment under the id at the holder")
            return
        if cid in self.retired:
            first = self.retired[cid]
            self.fail("duplicate", rel, n, f"{cid} is retired at {first['file']}:{first['line']} too; an id retires once: delete this line")
            return
        self.retired[cid] = {"id": cid, "file": rel, "line": n, "area": area, "title": title, "held": held, "text": line,
                             "cites": sorted({a + b for a, b in ID_RE.findall(title)} - {cid})}

    def _entry(self, rel, area, n, line, section, in_parked):
        if in_parked and line.startswith("- "):
            body = line[2:]
            park = {"file": rel, "line": n, "area": area, "text": line, "body": body,
                    "item": None, "kind": None, "trigger": None,
                    "cites": sorted({a + b for a, b in ID_RE.findall(body)})}
            m = NOT_DOING_RE.match(body)
            if m:
                park["item"], park["kind"], park["trigger"] = m.group(1).strip(), m.group(2), m.group(3).strip()
            self.parks.append(park)
            return
        if in_parked:
            return
        m = DEC_RE.match(line)
        if DEC_START.match(line) and not m:
            self.fail("grammar", rel, n,
                      "starts like a decision but is not `- **C<n> — title.** ruling ...`; "
                      "fix the bullet or move the text out of the registry")
            return
        if not m:
            return
        cid, title, body = m.group(1), m.group(2), m.group(3)
        cites = sorted({a + b for a, b in ID_RE.findall(body)} - {cid})
        entry = {"id": cid, "file": rel, "line": n, "area": area, "section": section,
                 "title": title, "body": body, "text": line, "cites": cites,
                 "markers": [mk for mk in MARKER_RE.findall(body)]}
        if cid in self.decisions:
            first = self.decisions[cid]
            self.fail("duplicate", rel, n,
                      f"{cid} is also at {first['file']}:{first['line']}; an id is never reused, "
                      "so one of these takes the next free id")
            return
        self.decisions[cid] = entry
        self.order.append(cid)

    # ---- the code --------------------------------------------------------
    def read_code(self):
        """Where each id is named in the code and tools, and which module docs
        name which area. Walks `crates/` (not target) and `tools/`."""
        if self.code is not None:
            return self.code
        held = defaultdict(list)      # id -> [(file, line)]
        moddoc = defaultdict(list)    # area -> [file]
        files = []                    # every file under crates/ and tools/
        for top in ("crates", "tools"):
            for dirpath, dirs, names in os.walk(self.path(top)):
                dirs[:] = [d for d in dirs if d not in ("target", "__pycache__")]
                for name in names:
                    full = os.path.join(dirpath, name)
                    rel = self.rel(full)
                    files.append(rel)
                    if not name.endswith(CODE_EXT):
                        continue
                    try:
                        with open(full, encoding="utf-8", errors="replace") as fh:
                            for n, line in enumerate(fh, 1):
                                for cid in re.findall(r"\bC\d+\b", line):
                                    held[cid].append((rel, n))
                                if n <= 200 and name.endswith(".rs"):
                                    for area in MODDOC_AREA.findall(line):
                                        if rel not in moddoc[area]:
                                            moddoc[area].append(rel)
                    except OSError:
                        pass
        self.code = {"held": held, "moddoc": moddoc, "files": files,
                     "by_base": defaultdict(list)}
        for rel in files:
            self.code["by_base"][os.path.basename(rel)].append(rel)
        return self.code

    def git_root(self):
        d = self.root
        while d != os.path.dirname(d):
            if os.path.exists(os.path.join(d, ".git")):
                return d
            d = os.path.dirname(d)
        return self.root

    def is_path(self, tok):
        """Whether a backticked token is a path this check should resolve."""
        if "/" not in tok or tok.startswith(("/", "http", "~", "-", "../")) or re.search(r"[<>*{}$]", tok):
            return False
        tok = tok.split("#")[0].split(":")[0]
        first, last = tok.split("/")[0], tok.rsplit("/", 1)[-1]
        return bool(PATH_EXT.search(last)) or os.path.isdir(self.path(first)) or os.path.isdir(os.path.join(self.git_root(), first))

    def resolve_path(self, tok):
        """A path the registry names, as the registry writes it: relative to
        the tree, to `crates/`, to one crate, or to the repository root."""
        tok = tok.split("#")[0].split(":")[0]
        bases = [self.root, self.path("crates"), self.git_root()]
        if os.path.isdir(self.path("crates")):   # `tests/wire.rs`, written after the crate's name
            bases += [self.path(os.path.join("crates", c)) for c in os.listdir(self.path("crates"))]
        return any(os.path.exists(os.path.join(base, tok)) for base in bases)

    def searched_files(self):
        """Every file under `crates/` (not target), `tools/` and `.github/`:
        where a *Pinned:* that names no file must find what it ticks, and
        where a bare file name is looked up."""
        if self.searched is None:
            self.searched = []
            for top in SEARCHED:
                self.searched += self._under(self.path(top))
        return self.searched

    def _under(self, top):
        found = []
        for dirpath, dirs, names in os.walk(top):
            dirs[:] = [d for d in dirs if d not in ("target", "__pycache__")]
            found += [os.path.join(dirpath, name) for name in sorted(names)]
        return found

    def text(self, full):
        if full not in self._text:
            try:
                with open(full, encoding="utf-8", errors="replace") as fh:
                    self._text[full] = fh.read()
            except OSError:
                self._text[full] = ""
        return self._text[full]

    def pinned_files(self, tok):
        """The files a path in a *Pinned:* names: the file itself, every file
        under a directory, or every file that carries a bare name. Empty
        means the path exists nowhere."""
        tok = tok.split("#")[0].split(":")[0]
        if not tok or tok.startswith(("/", "~")) or ".." in tok.split("/"):
            return []
        bases = [self.root, self.path("crates"), self.git_root()]
        if os.path.isdir(self.path("crates")):
            bases += [self.path(os.path.join("crates", c)) for c in sorted(os.listdir(self.path("crates")))]
        found = []
        for base in bases:
            full = os.path.join(base, tok)
            if os.path.isfile(full):
                found.append(full)
            elif os.path.isdir(full):
                found += self._under(full)
        if not found and "/" not in tok:
            found = [f for f in self.searched_files() if os.path.basename(f) == tok]
        return list(dict.fromkeys(found))

    def holder(self, tok):
        """The file a retired line's *Held by:* names, from the tree or the
        repository's root; None where it names no file."""
        if tok.startswith(("/", "~")) or ".." in tok.split("/"):
            return None
        for base in (self.root, self.git_root()):
            if os.path.isfile(os.path.join(base, tok)):
                return os.path.join(base, tok)
        return None

    def registry_files(self):
        return {os.path.abspath(self.path(rel)) for rel in [ROOT] + [m["file"] for m in self.areas.values()]}

    def cited_by(self, rel):
        """The entries a file cites by id, in the registry's order."""
        named = self.ids_in(rel)
        return [i for i in self.order if i in named]

    def retired_in(self, rel):
        """The retired ids a file cites, by number."""
        named = self.ids_in(rel)
        return sorted((i for i in self.retired if i in named), key=lambda i: int(i[1:]))

    def ids_in(self, rel):
        full = self.path(rel)
        return set(re.findall(r"\bC\d+\b", self.text(full))) if os.path.isfile(full) else set()

    def members(self):
        """The workspace manifest's members, as `Cargo.toml` lists them (a
        glob expanded); none where the root has no manifest."""
        full = self.path("Cargo.toml")
        if not os.path.isfile(full):
            return []
        with open(full, "rb") as fh:
            listed = tomllib.load(fh).get("workspace", {}).get("members", [])
        found = []
        for m in listed:
            for d in map(self.rel, sorted(glob.glob(m, root_dir=self.root)) if glob.has_magic(m) else [m]):
                if os.path.isfile(self.path(f"{d}/Cargo.toml")) and d not in found:
                    found.append(d)
        return found

    def workspace_areas(self):
        """The areas a root file the workspace reads reaches: each member's,
        read off its entry file's module doc as any file's is."""
        found = []
        for m in self.members():
            for entry in (f"{m}/src/lib.rs", f"{m}/src/main.rs"):
                if os.path.isfile(self.path(entry)):
                    found += [a for a in self.area_of_path(entry) if a not in found]
                    break
        return found

    def area_of_path(self, rel):
        """The area a file belongs to: the module doc names `decisions/<area>.md`
        near the top, else the area whose intro names the file or its crate."""
        full = self.path(rel)
        found = []
        if os.path.exists(full):
            with open(full, encoding="utf-8", errors="replace") as fh:
                for n, line in enumerate(fh, 1):
                    if n > 200:
                        break
                    for area in MODDOC_AREA.findall(line):
                        if area in self.areas and area not in found:
                            found.append(area)
        if found:
            return found
        crate = rel.split("/")[1] if rel.startswith("crates/") and rel.count("/") > 1 else None
        for area, meta in self.areas.items():
            toks = TICK_RE.findall(meta["intro"])
            if any(rel == t or rel.endswith("/" + t) for t in toks) or (crate and any(t.split("/")[0] == crate for t in toks)):
                found.append(area)
        return found


# ---- check -----------------------------------------------------------------
def section_text(body, marker):
    """The text of an entry's one `*<marker>:*` section, up to the next
    marker or the end, without its punctuation: empty means empty."""
    m = re.search(r"\*" + marker + r":\*(.*?)(?=\*(?:Why|Details|Pinned|Evidence):\*|$)", body)
    return bare(m.group(1)) if m else ""


def bare(text):
    """Text without its edge punctuation and whitespace of every kind
    (a tab, a no-break space): what is left is what was written."""
    return re.sub(r"^[\s.;,]+|[\s.;,]+$", "", text)


def clauses(title, body):
    """The clauses of an entry: its headline and its ruling, the text before
    `*Why:*`, each code span read as one word and parenthesised text left
    out, split at `. ` or `; ` and at a final `.` or `;`."""
    text = title + " " + body.partition("*Why:*")[0]
    text = re.sub(r"\([^)]*\)", "", re.sub(r"`[^`]*`", "X", text))
    return [c for c in re.split(r"[.;]\s+|[.;]$", text.strip()) if c.strip()]


def read_baseline(reg):
    """`decisions/shape-baseline.tsv`: id -> (headline bytes, clauses, line).
    No file is an empty baseline."""
    rows = {}
    if not os.path.exists(reg.path(BASELINE)):
        return rows
    for n, line in enumerate(reg._lines(BASELINE), 1):
        if not line.strip() or line.startswith("#"):
            continue
        parts = line.split("\t")
        if len(parts) != 3 or not re.fullmatch(r"C\d+", parts[0]) or not (parts[1].isdigit() and parts[2].isdigit()):
            reg.fail("baseline", BASELINE, n, "a row is `C<n>`, the headline's bytes and the clauses, tab-separated; "
                     "fix the row, or remove it if its entry meets the limits")
        elif parts[0] in rows:
            reg.fail("baseline", BASELINE, n, f"{parts[0]} has a row at line {rows[parts[0]][2]} too; an entry has one row: remove this one")
        else:
            rows[parts[0]] = (int(parts[1]), int(parts[2]), n)
    return rows


SPLIT = "say it in less, or split the entry: the second ruling takes a new id"


def check_shape(reg):
    """The entry rule's 6 and 8: a headline of at most 160 bytes and at most
    six clauses, or no further over either than the entry's baseline row."""
    base = read_baseline(reg)
    for i in reg.order:
        d = reg.decisions[i]
        where = (d["file"], d["line"])
        head, count = len(d["title"].encode()), len(clauses(d["title"], d["body"]))
        if i not in base:
            if head > HEAD_LIMIT:
                reg.fail("headline", *where, f"{i}'s headline is {head} bytes, over {HEAD_LIMIT}; a headline states the rule whole in one short sentence: {SPLIT}")
            if count > CLAUSE_LIMIT:
                reg.fail("clauses", *where, f"{i} has {count} clauses before its *Why:*, over {CLAUSE_LIMIT}; "
                         f"route a mechanism to the doc comment that cites {i}, or split the entry: the second ruling takes a new id")
            continue
        row_head, row_count, row_line = base[i]
        if head <= HEAD_LIMIT and count <= CLAUSE_LIMIT:
            reg.fail("baseline", BASELINE, row_line, f"{i} now meets both limits ({head} bytes, {count} clauses), so its row is stale; remove the row")
            continue
        if head > max(HEAD_LIMIT, row_head):
            reg.fail("baseline", *where, f"{i}'s headline is {head} bytes, over the {max(HEAD_LIMIT, row_head)} its row in {BASELINE} allows; "
                     f"the baseline only shrinks, so the row stays as it is: {SPLIT}")
        if count > max(CLAUSE_LIMIT, row_count):
            reg.fail("baseline", *where, f"{i} has {count} clauses, over the {max(CLAUSE_LIMIT, row_count)} its row in {BASELINE} allows; "
                     f"the baseline only shrinks, so the row stays as it is: {SPLIT}")
    for i, (_, _, row_line) in base.items():
        if i not in reg.decisions:
            reg.fail("baseline", BASELINE, row_line, f"{i} has a row and no entry, so the row is stale; remove the row")


def check_pinned(reg, file, line, label, pinned):
    """The entry rule's 7, on the text after one `*Pinned:*`: at most three
    files, and every ticked name exists."""
    ticks = PIN_TICK.findall(pinned)
    paths = [t for t in ticks if PIN_PATH.search(t)]
    if len(paths) > PIN_FILES:
        reg.fail("pinned", file, line, f"{label}'s *Pinned:* names {len(paths)} files, over {PIN_FILES}; keep a structural check, "
                 "then the test at the lowest crate that holds the property, then a test whose name carries the id, and drop the rest: "
                 "`show` lists where the code names the id")
    files, missing = [], False
    for tok in paths:
        found = reg.pinned_files(tok)
        files += found
        if found:
            continue
        missing = True
        if " " not in tok and reg.is_path(tok):
            continue    # the path check below reports it: a fault has one reporter
        reg.fail("pinned", file, line, f"{label}'s *Pinned:* names `{tok}`, which is no file under the tree, crates/ or one crate, "
                 "and no file name under crates/, tools/ or .github/; name the file that holds the property now, or untick what is not a file")
    if missing:
        return    # what the missing file was to hold is judged once it is named
    for tok in ticks:
        if PIN_PATH.search(tok):
            continue
        needles = {tok, tok.rsplit("::", 1)[-1]}
        if not any(n in reg.text(f) for f in (files if paths else reg.searched_files()) for n in needles):
            where = "no file it names holds" if paths else "nothing under crates/, tools/ or .github/ holds"
            reg.fail("pinned", file, line, f"{label}'s *Pinned:* ticks `{tok}`, which {where}; write the test's or the check's name as the code has it now "
                     "(a prefix as `c35_`), name the file that holds it, or untick what is not a name")


def check_retired(reg):
    """The retired rule: an id is entered or retired, never both, and each
    file a *Held by:* names is a file outside the registry that cites the id."""
    registry = reg.registry_files()
    for i, r in reg.retired.items():
        where = (r["file"], r["line"])
        if i in reg.decisions:
            d = reg.decisions[i]
            reg.fail("retired", *where, f"{i} is retired here and still an entry at {d['file']}:{d['line']}; an id is entered or retired, "
                     "never both: delete the entry once its reason stands at the holder, or delete this line")
        for tok in PIN_TICK.findall(r["held"]):
            full = reg.holder(tok)
            if full is None:
                reg.fail("retired", *where, f"{i}'s *Held by:* names `{tok}`, which is no file under the tree; name the file that holds "
                         f"{i} now, from the tree's root, or restore the entry if nothing does")
            elif os.path.abspath(full) in registry:
                reg.fail("retired", *where, f"{i}'s *Held by:* names `{tok}`, which is the registry; name the hook, check or test that holds "
                         f"{i}, its reason in a comment under the id there")
            elif not re.search(r"\b" + i + r"\b", reg.text(full)):
                reg.fail("retired", *where, f"{i}'s *Held by:* names `{tok}`, which does not cite {i}; write {i}'s reason in a comment under "
                         "the id there, or name the file whose comment carries it")


def check(reg, show_notes=True):
    known = set(reg.decisions) | set(reg.retired)
    # every cross-reference resolves
    for i in reg.order:
        d = reg.decisions[i]
        for c in d["cites"]:
            if c[0] == "C" and c not in known:
                reg.fail("cite", d["file"], d["line"], f"{i} names {c}, which no file defines; fix the id or add the decision")
            if c[0] == "P" and c not in reg.principles:
                reg.fail("cite", d["file"], d["line"], f"{i} names {c}, which AGENTS.md's principles do not define")
    for label, rows in (("a not-doing line", reg.parks), ("a retired line", reg.retired.values())):
        for p in rows:
            for c in p["cites"]:
                if c[0] == "C" and c not in known:
                    reg.fail("cite", p["file"], p["line"], f"{label} names {c}, which no file defines")
                if c[0] == "P" and c not in reg.principles:
                    reg.fail("cite", p["file"], p["line"], f"{label} names {c}, which AGENTS.md's principles do not define")
    # every retired line names files that hold its id, and no id is both
    check_retired(reg)
    # every entry has its Why and its Pinned, and no Details or Evidence
    for i in reg.order:
        d = reg.decisions[i]
        where = (d["file"], d["line"])
        for mk in ("Why", "Pinned"):
            n = d["markers"].count(mk)
            if n == 0:
                reg.fail("entry", *where, f"{i} has no *{mk}:*; the entry rule (this script's docstring) asks one"
                         + (", `nothing yet` when nothing holds it" if mk == "Pinned" else ""))
            elif n > 1:
                reg.fail("entry", *where, f"{i} has {n} *{mk}:* sections; the entry rule asks exactly one: merge them")
            elif not section_text(d["body"], mk):
                reg.fail("entry", *where, f"{i} has an empty *{mk}:*; write "
                         + ("the reason" if mk == "Why" else "the test that holds it, or `nothing yet`"))
        for mk in ("Details", "Evidence"):
            if mk in d["markers"]:
                reg.fail("entry", *where, f"{i} carries *{mk}:*; the entry rule has none: `show {i}` lists where the code names it, "
                         "and evidence is cited in the ruling or the *Why:* with its gloss")
    # every entry keeps its shape, or stays within its baseline row
    check_shape(reg)
    # every *Pinned:*, an entry's or an invariant's, names at most three files and only names that exist
    for i in reg.order:
        d = reg.decisions[i]
        if d["markers"].count("Pinned") == 1:
            check_pinned(reg, d["file"], d["line"], i, d["body"].partition("*Pinned:*")[2])
    for k, text, at in reg.invariants:
        flat = " ".join(part.strip() for part in text.split("\n"))
        n = flat.count("*Pinned:*")
        if n != 1:
            reg.fail("invariant", ROOT, at, f"invariant {k} has {n or 'no'} *Pinned:*{' sections' if n else ''}; an invariant ends with one, naming the check or the test that fails "
                     "when it breaks, or `nothing yet`")
        elif not bare(flat.partition("*Pinned:*")[2]):
            reg.fail("invariant", ROOT, at, f"invariant {k} has an empty *Pinned:*; name the check or the test that fails when it breaks, or `nothing yet`")
        else:
            check_pinned(reg, ROOT, at, f"invariant {k}", flat.partition("*Pinned:*")[2])
    # every not-doing line states its trigger or its refusal, and is not struck through
    for p in reg.parks:
        where = (p["file"], p["line"])
        if p["item"] is None:
            reg.fail("notdoing", *where, "a not-doing line is `- <item>: not until <trigger>` or `- <item>: refused …`; "
                     "this one states neither, so it is re-argued every time it is read")
        elif p["kind"] == "not until" and not bare(p["trigger"]):
            reg.fail("notdoing", *where, "this line says `not until` and names no trigger")
        if "~~" in p["body"]:
            reg.fail("notdoing", *where, "a struck-through line is deleted, not kept; delete the bullet")
    # every path the registry names exists
    seen = set()
    retired_lines = {(r["file"], r["line"]) for r in reg.retired.values()}   # its holders are the retired check's
    for rel in [ROOT] + [m["file"] for m in reg.areas.values()]:
        if not os.path.exists(reg.path(rel)):
            continue
        for n, line in enumerate(reg._lines(rel), 1):
            if (rel, n) in retired_lines:
                continue
            for m in TICK_RE.finditer(line):
                tok = m.group(1)
                if not reg.is_path(tok) or (rel, tok) in seen or HISTORY.match(line, m.end() - 1):
                    continue
                seen.add((rel, tok))
                if not reg.resolve_path(tok):
                    reg.fail("path", rel, n, f"`{tok}` is named here and exists nowhere under the tree, crates/ or the repository; "
                             "point at the file that holds it now, or cite history as `<path>` at `<commit>`")
    # a module doc that names an area names one that exists
    code = reg.read_code()
    for area, files in code["moddoc"].items():
        if area not in reg.areas:
            for f in files:
                reg.fail("routing", f, 1, f"names decisions/{area}.md, which does not exist; name the area's file")
    # every file under a crate's src has an area, so `pack --path` prints its headlines
    for full in reg._under(reg.path("crates")):
        rel = reg.rel(full)
        if rel.split("/")[2:3] == ["src"] and not reg.area_of_path(rel):
            reg.fail("routing", rel, 1, "no area governs this file, so `pack --path` prints no area's other rulings for it; "
                     f"name `{rel.split('/')[1]}` in the intro of its area's `decisions/<area>.md`, or that file in this one's module doc")
    # notes: soft shape, reported and never failed
    unrouted = [a for a in reg.areas if a not in code["moddoc"]]
    if unrouted:
        reg.notes.append("no module doc names " + ", ".join(f"decisions/{a}.md" for a in unrouted)
                         + " — `pack --path` reaches the area only through its intro's file list")
    # report
    for kind, file, line, msg in sorted(reg.faults, key=lambda f: (f[1], f[2], f[0])):
        print(f"FAIL  {kind:<9} {file}:{line}  {msg}")
    if show_notes:
        for note in reg.notes:
            print(f"note  {note}")
    if reg.faults:
        print(f"{len(reg.faults)} fault(s) in the registry")
        return 1
    print(f"ok    registry  {len(reg.decisions)} decisions and {len(reg.retired)} retired in {1 + len(reg.areas)} files, {len(reg.parks)} not-doing lines, "
          f"{len(set(reg.principles.values()))} principles folding {len(reg.principles)} ids, "
          f"{len(reg.invariants)} invariants: every cross-reference resolves, every entry has its Why and its Pinned and keeps its shape, "
          "every Pinned names at most three files and only names that exist, every not-doing line states its trigger, "
          "every retired line names files that cite its id, every path named exists, every file under a crate's src has an area")
    return 0


# ---- list, show ------------------------------------------------------------
def short(s, n=96):
    return s if len(s) <= n else s[: n - 1] + "…"


def cmd_list(reg, what, area):
    """Each headline whole: the entries, then the retired lines, marked, so
    the highest id printed is the highest ever given; then "Not doing"."""
    counts = []
    if what in ("decisions", "all"):
        rows = [reg.decisions[i] for i in reg.order if not area or reg.decisions[i]["area"] == area]
        for d in rows:
            print(f"{d['id']:<5} {d['area']:<14} {d['title']}")
        counts.append(f"{len(rows)} decisions")
    if what in ("decisions", "retired", "all"):
        rows = [r for r in reg.retired.values() if not area or r["area"] == area]
        for r in rows:
            print(f"{r['id']:<5} {r['area']:<14} retired: {r['title']}  [{r['file']}:{r['line']}]")
        counts.append(f"{len(rows)} retired")
    if what in ("parks", "all"):
        rows = [p for p in reg.parks if not area or p["area"] == area]
        for p in rows:
            item = p["item"] or p["body"]
            print(f"not   {p['area']:<14} {item}  [{p['file']}:{p['line']}]")
        counts.append(f"{len(rows)} not-doing lines")
    print(", ".join(counts))


def label(reg, cid):
    """A cited id's headline, as `show` names it: an entry's, a retired
    line's marked, or a principle's."""
    if cid in reg.decisions:
        return short(reg.decisions[cid]["title"], 60)
    if cid in reg.retired:
        return short("retired: " + reg.retired[cid]["title"], 60)
    return short(reg.principles.get(cid, "?"), 60)


def cmd_show(reg, cid):
    code = reg.read_code()
    if cid in reg.decisions:
        d = reg.decisions[cid]
        print(f"{d['file']}:{d['line']}  ({d['area']}; {d['section']})\n\n{d['text']}\n")
        if d["cites"]:
            print("Names: " + ", ".join(f"{c} ({label(reg, c)})" for c in d["cites"]))
    elif cid in reg.retired:
        r = reg.retired[cid]
        print(f"{r['file']}:{r['line']}  ({r['area']}; {RETIRED})\n\n{r['text']}\n")
        print(f"Retired: its reason is the comment under {cid} at each file *Held by:* names, and its id is never reused.")
        for tok in PIN_TICK.findall(r["held"]):
            full = reg.holder(tok)
            lines = [n for n, l in enumerate(reg.text(full).splitlines(), 1) if re.search(r"\b" + cid + r"\b", l)] if full else []
            print(f"Held by {tok}: " + (", ".join(f"line {n}" for n in lines) if lines else "it does not cite the id; `check` refuses this"))
    elif cid in reg.principles:
        print(f"{ROOT}  {cid}: {reg.principles[cid]}\n")
    else:
        print(f"no entry {cid}; `list` shows the ids", file=sys.stderr)
        return 2
    named_by = [i for i in reg.order if cid in reg.decisions[i]["cites"]]
    parks_by = [p for p in reg.parks if cid in p["cites"]]
    retired_by = [r for r in reg.retired.values() if cid in r["cites"]]
    if named_by or parks_by or retired_by:
        print("Named by: " + ", ".join(named_by + [f"a not-doing line at {p['file']}:{p['line']}" for p in parks_by]
                                       + [f"retired {r['id']}" for r in retired_by]))
    held = code["held"].get(cid, [])
    if held:
        print(f"Held in code ({len(held)} places): " + ", ".join(f"{f}:{n}" for f, n in held[:12]) + (" …" if len(held) > 12 else ""))
    else:
        print("Held in code: nowhere — no test, doc comment or tool names it")
    return 0


# ---- pack ------------------------------------------------------------------
NOT_REPEATED = ("`AGENTS.md` is not repeated here: every session has it loaded, with the invariants, the cross-cutting rulings "
                "and the principles. What follows is from `decisions/<area>.md`, which is the authority; "
                "`python3 -I tools/bothy.py show C<n>` prints one entry whole.")


def not_doing(reg, a):
    meta, parks = reg.areas[a], [p for p in reg.parks if p["area"] == a]
    if not parks:
        return []
    out = [(meta["park_heading"] or f"## {NOT_DOING}").replace("## ", f"## `{a}`: ", 1), ""]
    if meta["park_intro"]:
        out += [meta["park_intro"], ""]
    return out + [p["text"] for p in parks] + [""]


def cmd_pack(reg, area, path):
    if path:
        return pack_path(reg, path)
    if area not in reg.areas:
        print(f"no area {area}; areas: {', '.join(sorted(reg.areas))}", file=sys.stderr)
        return 2
    code = reg.read_code()
    meta = reg.areas[area]
    title = re.sub(r"^Decisions\s+—\s+", "", meta["title"])
    out = [f"# What to read before touching `{area}`", "", NOT_REPEATED, "",
           f"## Rulings for `{area}` — {title}", "", meta["intro"], ""]
    current = None
    for i in reg.order:
        d = reg.decisions[i]
        if d["area"] != area:
            continue
        if d["section"] != current:
            current = d["section"]
            out += [f"### {current}", ""]
        out.append(d["text"])
    out.append("")
    out += not_doing(reg, area)
    out += ["## Where each ruling is held (file:line that names it; the mechanism lives there)", ""]
    for i in reg.order:
        if reg.decisions[i]["area"] != area:
            continue
        firsts, seen = [], set()
        for f, n in code["held"].get(i, []):
            if f not in seen:
                seen.add(f)
                firsts.append(f"{f}:{n}")
        out.append(f"- {i}: " + (", ".join(firsts[:6]) + (" …" if len(firsts) > 6 else "") if firsts else "nothing names it yet"))
    out.append("")
    mods = sorted(code["moddoc"].get(area, []))
    if mods:
        out += ["## Module docs that name this area (read the one you will change)", ""] + [f"- {m}" for m in mods] + [""]
    emit_sized(out)
    return 0


def emit_sized(out):
    """Write the lines, then a last line that says the size of the whole,
    that line included, so a reader knows what a pack cost and a caller
    compares two without counting them. The bytes are written as counted,
    UTF-8 with `\n` endings, past the text layer of stdout, whose
    encoding and newline translation differ by platform (a Windows
    console writes `\r\n`), so the count is of what was written."""
    body = ("\n".join(out) + "\n").encode("utf-8")
    n = len(body)
    while True:
        line = f"{n} bytes, this line included.\n".encode("utf-8")
        if len(body) + len(line) == n:
            break
        n = len(body) + len(line)
    sys.stdout.flush()
    sys.stdout.buffer.write(body + line)
    sys.stdout.buffer.flush()


def pack_path(reg, paths):
    """What the files' own citations lead to: the entries any of them cites,
    whole and once, then the other headlines of each area they fall in,
    once, then each area's "Not doing"."""
    rels, missing = [], []
    for path in paths:
        rel = reg.rel(path)
        if rel.startswith("..") or not os.path.exists(reg.path(rel)):
            missing.append(path)
        elif rel not in rels:
            rels.append(rel)
    if missing:
        for path in missing:
            print(f"no file {path} in {reg.root}: `pack --path` reads files that exist, named from the repository's root. "
                  f"`git ls-files '*{reg.rel(path).rsplit('/', 1)[-1]}'` finds one by its name; `pack --area <area>` needs no file.",
                  file=sys.stderr)
        return 2
    areas, reaching, unrouted, cites, holds = [], [], [], {}, {}
    for rel in rels:
        found = reg.area_of_path(rel)
        # A root file the workspace reads (its manifest, its lock, a tool's
        # `.toml` beside them) is named by no module doc and no intro; it
        # reaches every member the manifest lists, so it is routed to theirs.
        if not found and "/" not in rel and rel.endswith((".toml", ".lock")):
            found = reg.workspace_areas()
            if found:
                reaching.append(rel)
        if not found:
            unrouted.append(rel)
        areas += [a for a in found if a not in areas]
        cites[rel] = reg.cited_by(rel)
        holds[rel] = reg.retired_in(rel)
    cited = [i for i in reg.order if any(i in c for c in cites.values())]
    whole = [i for i in cited if reg.decisions[i]["area"] != "cross-cutting"]
    loaded = [i for i in cited if reg.decisions[i]["area"] == "cross-cutting"]
    names = ", ".join(f"`{rel}`" for rel in rels)
    out = [f"# What to read before touching {names}", "", NOT_REPEATED, "",
           f"## The rulings {names} {'cites' if len(rels) == 1 else 'cite'}", ""]
    if len(rels) > 1:
        out += [f"- `{rel}`: " + (", ".join(cites[rel] + [f"retired {i}" for i in holds[rel]]) or "none by id")
                for rel in rels] + [""]
    out += [reg.decisions[i]["text"] for i in whole]
    if loaded:
        out += ([""] if whole else []) + ["Cited from `AGENTS.md`: " + ", ".join(loaded) + "."]
    held = {}
    for rel in rels:
        for i in holds[rel]:
            held.setdefault(i, []).append(f"`{rel}`")
    if held:
        out += ([""] if cited else []) + ["Retired, so no entry is printed: the comment beside the id at each holder is "
                                          "its rule. " + "; ".join(f"{i} ({reg.retired[i]['area']}), cited by "
                                                                   + " and ".join(by) + ", held by "
                                                                   + reg.retired[i]["held"].strip().rstrip(".")
                                                                   for i, by in sorted(held.items(), key=lambda kv: int(kv[0][1:]))) + "."]
    if not cited and not held:
        out.append("It cites none by id." if len(rels) == 1 else "They cite none by id.")
    out.append("")
    for rel in reaching:
        out += [f"`{rel}` is a root file the workspace reads, so it reaches every member the manifest lists: every "
                "cross-cutting ruling of `AGENTS.md` bears on it, C1's dependency edges first, and the areas its "
                "members name follow.", ""]
    for rel in unrouted:
        of = {reg.decisions[i]["area"] for i in cites[rel]} | {reg.retired[i]["area"] for i in holds[rel]}
        theirs = [a for a in reg.areas if a in of]
        why = (f"No area governs `{rel}`: no module doc near its top names a `decisions/<area>.md` and no area's "
               "intro names it, so no area's other rulings are printed for it. ")
        if theirs:
            why += ("What it cites is above, and by those ids it falls in " + ", ".join(f"`{a}`" for a in theirs)
                    + "; `pack --area <area>` prints one whole.")
        elif cites[rel]:
            why += "It cites only rulings of `AGENTS.md`, which every session has loaded."
        else:
            why += ("It cites no ruling by id, retired or standing, so only `AGENTS.md` binds it; `pack --area <area>` prints an area "
                    "whole. Areas: " + ", ".join(sorted(reg.areas)) + ".")
        out += [why, ""]
    for a in areas:
        meta = reg.areas[a]
        title = re.sub(r"^Decisions\s+—\s+", "", meta["title"])
        rest = [i for i in reg.order if reg.decisions[i]["area"] == a and i not in whole]
        if rest:
            out += [f"## The other rulings of `{a}` — {title} (headlines; `{meta['file']}` has each whole)", ""]
            out += [f"- {i} — {reg.decisions[i]['title']}" for i in rest] + [""]
        out += not_doing(reg, a)
    emit_sized(out)
    return 0


# ---- main ------------------------------------------------------------------
def main(argv):
    ap = argparse.ArgumentParser(prog="bothy", description=__doc__.split("\n\n")[0], add_help=True)
    ap.add_argument("--root", help="the tree to read (default: the script's parent directory)")
    sub = ap.add_subparsers(dest="verb", required=True)
    c = sub.add_parser("check", help="lint the registry; exit 1 on a fault")
    c.add_argument("--no-notes", action="store_true", help="print faults only")
    l = sub.add_parser("list", help="one line per decision, retired line and not-doing line")
    l.add_argument("what", nargs="?", default="all", choices=["all", "decisions", "retired", "parks"])
    l.add_argument("--area")
    s = sub.add_parser("show", help="one entry or retired line, what it names, what names it, where code holds it")
    s.add_argument("id")
    p = sub.add_parser("pack", help="what to read before touching an area or a file")
    g = p.add_mutually_exclusive_group(required=True)
    g.add_argument("--area")
    g.add_argument("--path", nargs="+", metavar="FILE", help="one or more files, named from the repository's root")
    args = ap.parse_args(argv)
    root = args.root or os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
    root = os.path.abspath(root)
    reg = Registry(root)
    if args.verb == "check":
        return check(reg, show_notes=not args.no_notes)
    if reg.faults:
        check(reg, show_notes=False)
        print("fix the registry before reading it", file=sys.stderr)
        return 1
    if args.verb == "list":
        return cmd_list(reg, args.what, args.area) or 0
    if args.verb == "show":
        return cmd_show(reg, args.id)
    if args.verb == "pack":
        return cmd_pack(reg, args.area, args.path)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
