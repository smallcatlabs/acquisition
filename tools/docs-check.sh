#!/usr/bin/env bash
# docs-check.sh — the documentation half of the quality gate.
#
# Its checks, by number, all mechanical (P4 and P5, `AGENTS.md`,
# "Principles": a rule that can be broken silently becomes a lint):
#
#   1. The road's shape: `roadmap/README.md` is the order of what is
#      next, as issue lines, and holds no text of its own (C180, the
#      road's order). `tools/road.py` says what a line may be. No
#      document has a byte budget
#      (`decisions/process.md`, "Not doing").
#   2. The decision registry: one bullet per decision with no history in
#      it, a capped count of cross-cutting ones in `AGENTS.md`, every
#      cited id an entry or a retired line, and the uncited entries
#      reported. An entry's length is no check of this script, nor a
#      retired line's form: `tools/bothy.py` holds both.
#  2b. Cited commits: a hash in the governed files is a commit of this
#      history, and a history citation, `<path>` at `<hash>`, names the
#      path as it was at that commit.
#   3. Stale identifiers. A backticked code identifier in a control
#      document that no source file contains, comments included, is a
#      parallel description that has rotted. Checked: `Type::path` items
#      by their last segment, CamelCase types, snake_case names with an
#      underscore, ACQ_* knobs, and *.rs / *.sh / *.py / *.sql paths,
#      each matched whole, as the tail of a source file's path.
#   4. The README's form: one line per verb in the tour, a row per knob.
#   5. The clone's hooks: `core.hooksPath` names `.githooks`, whose
#      hooks write Claude's trailer as `Assisted-by:` and refuse an
#      agent's commit that names no assistant (C184). A note,
#      never a failure: a clone that only builds (CI) needs no hook, and
#      the setting is the clone's, so `AGENTS.md` says to make it once.
#   6. Document paths: a backticked document name in the governed files
#      names a file in this tree, or is cited at its commit.
#   7. Goldens: every golden file is named by a `golden(` call in its
#      stem's test file, so none outlives the test that wrote it (C122).
#   8. The gate's stages: the names `AGENTS.md`, "Quality gate", gives
#      after "Its stages, in order:" are `tools/gate.sh`'s `names=(…)`,
#      in the same order.
#   9. Working papers: no brief and no saved review of a step whose close
#      is in history stands in the tree (C178, the close commit), but the
#      few on the check's list, each until the issue it waits on closes.
#
# Exit 1 on any failure; the report names each offender.
set -euo pipefail
cd "$(dirname "$0")/.."

fail=0

# ---- 1. the road's shape ---------------------------------------------------
if ! road=$(python3 -I tools/road.py check); then fail=1; fi
printf '%s\n' "$road"

# ---- 2. the decision registry ------------------------------------------
# Every decision is one bullet; every `C<n>` cited anywhere is an entry
# of the registry or a retired line, one bullet under an area file's
# "Retired" (`tools/bothy.py`, the retired rule), since a retired id
# stays cited by the holder its reason moved to; a decision nothing
# cites is reported (enforced by nothing is
# either a lint, a test, or a smell). "Anywhere" is the code, the tools,
# the skills, the workflows, the control documents, the review checklist,
# the history and the roadmap — and never the registry's own
# cross-references, which are not a test, a doc or a tool naming the
# decision. The workflows are read in their *.yml, as 2b reads them: a
# ruling cited only from one would be reported uncited. Two kinds of
# roadmap file
# are read by neither this scan nor 2b's, being text no session may
# correct: a saved review (`roadmap/reviews/`, an outside model's answer
# verbatim, until its step's close) and the dated assessment
# (`roadmap/STATE-*.md`, corrected only when an outside review shows a
# sentence wrong).
SKIP_ROADMAP=(--exclude-dir=reviews --exclude='STATE-*.md')
# One matcher for a commit written as history, read by every scan that
# looks for commits (the history scan below, the cited commits and the
# history citations in 2b, the document paths in 6), each in Python:
# "at", then 7 to 40 hex with or without backticks, letters alone
# included: with a spelling of its own, a scan lets an unbackticked
# hash, or one of nine letters, escape it. Between "at" and the hash, a
# space or a line break and a
# comment's leader (`//`, `//!`, `///`, `#`), as `LEAD` admits between a
# path and "at", so a citation wrapped after "at" is read by both 2b
# scans, never passed silently. A `^` after the hash is its parent, as
# git reads it: a file deleted at a commit is cited at `<hash>^`, and
# the history citations look it up there, not at the commit that
# deleted it.
AT_HASH='\bat(?:\s|//[!/]?|#)+`?[0-9a-f]{7,40}\b\^?`?'
reg=$(mktemp)
# entries are single lines in the registry (one bullet, no continuation),
# spread over AGENTS.md (cross-cutting only) and decisions/*.md (per area);
# a retired line has an entry's opening and is not one, so the area files
# are read section by section, each file's from its top.
retired_section='FNR == 1 { r = 0 } /^## / { r = ($0 == "## Retired") }'
grep -hE '^- \*\*C[0-9]+ ' AGENTS.md >"$reg"
awk "$retired_section"' !r && /^- \*\*C[0-9]+ /' decisions/*.md >>"$reg"
retired=$(awk "$retired_section"' r && /^- \*\*C[0-9]+ /' decisions/*.md | grep -oE '^- \*\*C[0-9]+' | sed 's/^- \*\*//' | sort -u || true)
nretired=$(printf '%s\n' "$retired" | grep -c . || true)
dups=$(grep -oE '^- \*\*C[0-9]+' "$reg" | sort | uniq -d | sed 's/^- \*\*//' | tr '\n' ' ')
if [[ -n $dups ]]; then echo "DUPLICATE decision id across registry files: $dups"; fail=1; fi
CROSS_LIMIT=18
cross=$(grep -cE '^- \*\*C[0-9]+ ' AGENTS.md)
if ((cross > CROSS_LIMIT)); then
  printf 'CROSS   %-18s %5d always-loaded decisions > %d — move area rulings to decisions/<area>.md\n' AGENTS.md "$cross" "$CROSS_LIMIT"; fail=1
else
  printf 'ok      %-18s %5d always-loaded decisions (limit %d)\n' AGENTS.md "$cross" "$CROSS_LIMIT"
fi
ids=$(grep -oE '^- \*\*C[0-9]+' "$reg" | sed 's/^- \*\*//' | sort -u)
count=$(printf '%s\n' "$ids" | grep -c .)
# An entry carries no history (the entry rule, `tools/bothy.py`'s
# docstring): no date, no commit, no owner's quote, no "Amended",
# "Decided" or "Ruled", no seat call number. `git log -S'C<n>'` and the
# commit messages hold the story; a marker is refused by name, with the
# entry that carries it. The words are matched as written, so a ruling
# may still say a thing is "ruled first". A bare word of hex letters
# alone is no commit; one written as history (`AT_HASH`, above) is.
# The owner's quote is refused in every form the registry has carried:
# `owner:`, a parenthesis naming him as the source
# ("(the owner, #166)"), his word or ruling followed by a colon, a
# semicolon or a quotation mark, "Under the owner's word." or
# "Under the owner's delegation." as a sentence of its own, his words
# quoted, and his name. Each form is matched in any case ("The owner's
# word:" opening a sentence), except the sentence, which is one by its
# capital, and his name, which is one by its capital. A ruling may still
# name him as a party: "the owner rules", "a fourth is the owner's word,
# quoted in the commit".
history=$(python3 -I - "$reg" "$AT_HASH" <<'PY'
import re, sys
MARKERS = [
    ("a date", r"\b\d{4}-\d{2}-\d{2}\b"),
    ("a commit", r"\b(?=[0-9a-f]*[0-9])[0-9a-f]{7,40}\b|" + sys.argv[2]),
    ("an owner's quote", r"(?i:\bowner:"
        r"|\(the owner\b"
        r"|\bthe owner's (?:words?|ruling)\s*(?:[:;]|,?\s*[\"“])"
        r"|\bhis words?\s*[:,]?\s*[\"“])"
        r"|(?:^|[.*]\s)Under the owner's (?:words?|ruling|delegation)\."
        r"|\bTom\b"),
    ('"verbatim"', r"(?i:\bverbatim\b)"),
    ('"Amended"', r"\bAmended\b"),
    ('"Decided"', r"\bDecided\b"),
    ('"Ruled"', r"\bRuled\b"),
    ("a call number", r"\bcalls? \d+"),
]
for line in open(sys.argv[1], encoding="utf-8"):
    cid = re.match(r"- \*\*(C\d+)", line).group(1)
    for name, rx in MARKERS:
        m = re.search(rx, line)
        if m:
            print(f"HISTORY {cid:<18} carries {name} ({m.group(0)!r}): git holds the story; take it out of the entry")
PY
) || { echo "HISTORY the scan itself failed"; fail=1; }
if [[ -n $history ]]; then printf '%s\n' "$history"; fail=1; else printf 'ok      %-18s %5d decisions and %d retired, none carrying a history marker\n' registry "$count" "$nretired"; fi
# AGENTS.md is read without its entry lines: it holds the cross-cutting
# entries, and an entry is not a citation of itself.
cited=$( { grep -rhoE '\bC[0-9]+\b' crates tools README.md GLOSSARY.md search/DIGEST.md RUN-LEDGER.md SEAT-LEDGER.md TESTING-NOTES.md SURFACES.md search/MEASUREMENTS.md search/LEDGER.md REVIEW-CHECKLIST.md HISTORY.md roadmap .claude/skills .github 2>/dev/null \
  --include='*.rs' --include='*.sh' --include='*.py' --include='*.md' --include='*.yml' "${SKIP_ROADMAP[@]}"
  grep -vE '^- \*\*C[0-9]+ ' AGENTS.md | grep -oE '\bC[0-9]+\b' || true; } | sort -u)
unknown=$(comm -13 <(printf '%s\n' $ids $retired | sort -u) <(printf '%s\n' "$cited") | grep . || true)
if [[ -n $unknown ]]; then
  printf 'UNKNOWN decision id cited outside the registry, neither an entry nor a retired line: %s\n' "$unknown" | tr '\n' ' '; echo
  fail=1
fi
uncited=$(comm -23 <(printf '%s\n' "$ids") <(printf '%s\n' "$cited") | tr '\n' ' ')
[[ -n $uncited ]] && printf 'note    uncited decisions (no test, doc, or tool names them): %s\n' "$uncited"
rm -f "$reg"

# ---- 2b. cited commits ----------------------------------------------------
# A backticked 7-8 hex token in the governed documents, and a hash
# written as history (`AT_HASH`, above), names a commit of this history
# — an ancestor of HEAD — or carries its repository as `<repo>@<hash>`
# (the search tracks' form for the RePoE clones). A hash
# that resolves only because another branch is fetched dies in a clone
# of this branch: a master-side twin of a cherry-picked commit, or a
# review branch's commit.
#
# The governed files, one scope for the document scans: the roots below,
# their *.rs, *.sh, *.py and *.md files, and for the cited commits here
# and the history citations after them their *.toml and *.yml files too
# (CITED_KINDS), since a manifest, a shipped table's header and a
# workflow's comments cite commits as the code does (a table's source
# can cite a deleted tool where neither scan would read it). The
# root manifests and the workflows are roots for that reason;
# `audits/`, dated records, is not. The cited commits and the history
# citations read the roadmap under SKIP_ROADMAP's two exclusions alone
# (its saved reviews, its dated assessment), as the registry's citations
# do; the document paths (6) read the roadmap's plan alone.
governed=(crates tools README.md GLOSSARY.md search/DIGEST.md RUN-LEDGER.md SEAT-LEDGER.md TESTING-NOTES.md SURFACES.md search/MEASUREMENTS.md search/LEDGER.md AGENTS.md decisions .claude/skills REVIEW-CHECKLIST.md HISTORY.md roadmap Cargo.toml deny.toml about.toml .github)
CITED_KINDS=(rs sh py md toml yml)
# Every history citation, `<path>` at `<hash>` (or "whole at"), names
# the path as it was at that commit: `git cat-file` must find it there,
# since a citation naming the path as it is now names what the cited
# commit may never have held. A token with
# no slash and no extension is a name, not a path, and a token with a
# placeholder (`<name>`, a glob) is a pattern, as the document paths (6)
# and bothy read it: neither is read. The roadmap is read under SKIP_ROADMAP's exclusions, as the cited commits
# are. Both scans read the governed files whole, in one walk, so a
# citation wrapped across a line end is read as one.
if ! cites=$(python3 -I - "$AT_HASH" "${CITED_KINDS[*]}" "${governed[@]}" <<'PY'
import os, re, subprocess, sys
at, kinds, roots = sys.argv[1], tuple("." + k for k in sys.argv[2].split()), sys.argv[3:]
LEAD = r"(?:\s|//[!/]?|#)*"   # a line break, and a comment's leader, may fall between
cite = re.compile(r"`([^`\s]+)`,?" + LEAD + r"(?:whole" + LEAD + r")?(" + at + ")")
written = re.compile(r"`([0-9a-f]{7,8})`|" + at)
rev_of = lambda h: re.search(r"([0-9a-f]{7,40}\^?)`?$", h).group(1)   # the commit, `^` its parent
hex_of = lambda h: rev_of(h).rstrip("^")
def files():   # SKIP_ROADMAP's exclusions, as grep applies them: a directory named reviews, a file STATE-*.md
    for r in roots:
        if os.path.isfile(r): yield r; continue
        for d, ds, fs in os.walk(r):
            ds[:] = sorted(x for x in ds if x not in ("target", "reviews"))
            yield from (os.path.join(d, f) for f in sorted(fs)
                        if f.endswith(kinds) and not re.fullmatch(r"STATE-.*\.md", f))
commits = {}; found = []
for f in files():
    text = open(f, encoding="utf-8").read()
    line = lambda m: text.count("\n", 0, m.start()) + 1
    for m in written.finditer(text):
        commits.setdefault(m.group(1) or hex_of(m.group(0)), (f, line(m)))
    for m in cite.finditer(text):
        path, h = m.group(1).rstrip("/"), rev_of(m.group(2))
        if ("/" in path or re.search(r"\.\w+$", path)) and not re.search(r"[<>*{}$]", path):
            found.append((f, line(m), path, h))
# A cited commit is an ancestor of HEAD.
revs = subprocess.run(["git", "rev-list", "HEAD"], capture_output=True, text=True, check=True).stdout.split()
dead = [(h, w) for h, w in sorted(commits.items()) if not any(r.startswith(h) for r in revs)]
for h, (f, n) in dead:
    print(f"COMMIT  {f}:{n} `{h}` is not in this history — cite the twin that is, or <repo>@{h}")
if not dead:
    print(f"ok      {'commits':<18} {len(commits):5d} cited commits, every one in this history")
# A history citation names the path as it was at its commit.
answer = subprocess.run(["git", "cat-file", "--batch-check"], input="".join(f"{h}:{p}\n" for _, _, p, h in found),
                        capture_output=True, text=True, check=True).stdout.splitlines()
assert len(answer) == len(found), "git cat-file answered %d of %d" % (len(answer), len(found))
bad = [c for c, a in zip(found, answer) if not re.fullmatch(r"[0-9a-f]{40} \w+ \d+", a)]
for f, n, path, h in bad:
    print(f"CITE    {f}:{n} `{path}` is not at {h}: name the path as it was there")
if not bad:
    print(f"ok      {'citations':<18} {len(found):5d} history citations, each path there at its commit")
sys.exit(1 if dead or bad else 0)
PY
); then fail=1; fi
printf '%s\n' "$cites"

# ---- 3. stale identifiers -----------------------------------------------
# The haystack is the code and its schemas, and the skills' own scripts
# (the seat's drivers live only under `.claude/skills`); docs never vouch for
# docs. The checked documents are the ones a session reads to act: the
# entry, the README, the glossary (its lines name code concepts), the
# review checklist (its "Held by" column names tests and mechanisms) and
# the skills.
# A name is looked for in the haystack's text; a path (a token ending in
# a source file's extension) is matched whole, as the tail of a file's
# path in the scan, so `tools/ate.sh` is not found in `tools/gate.sh`.
hay=$(mktemp); paths=$(mktemp)
trap 'rm -f "$hay" "$paths"' EXIT
find crates tools .claude/skills -type f \( -name '*.rs' -o -name '*.sh' -o -name '*.py' -o -name '*.sql' -o -name '*.toml' \) \
  -not -path '*/target/*' -print0 | xargs -0 cat >"$hay"
find crates tools .claude/skills -type f -not -path '*/target/*' | sed 's|^|/|' >"$paths"

missing=0
for doc in AGENTS.md README.md GLOSSARY.md REVIEW-CHECKLIST.md .claude/skills/*/SKILL.md; do
  # backticked tokens without spaces, then the shapes worth checking
  grep -o '`[^` ]\{3,\}`' "$doc" | tr -d '`' | sort -u | while read -r tok; do
    path=0
    case "$tok" in
      *::*)                      needle=${tok##*::} ;;                # Store::record → record
      *'*'*)                     continue ;;                          # a glob names no one file
      *.rs|*.sh|*.py|*.sql)      path=1; needle=$tok ;;
      ACQ_*)                     needle=${tok%%=*} ;;
      *_*)                       [[ $tok =~ ^[A-Za-z_][A-Za-z0-9_]*$ ]] || continue; needle=$tok ;;
      *)                         [[ $tok =~ ^[A-Z][a-z]+[A-Z][A-Za-z0-9]*$ ]] || continue; needle=$tok ;;
    esac
    needle=${needle%\(\)}
    # observed GGG data values quoted in rulings, not code
    case "$needle" in BodyArmour|DefaultAttackSkills|SkillSlots) continue ;; esac
    [[ -n $needle ]] || continue
    if ((path)); then
      awk -v t="/$needle" 'substr($0, length($0) - length(t) + 1) == t { f = 1; exit } END { exit !f }' "$paths" && continue
    else
      grep -qF -- "$needle" "$hay" && continue
    fi
    printf 'STALE   %-18s `%s`\n' "$doc" "$tok"
    echo x >>"$hay.miss"
  done
done
if [[ -f "$hay.miss" ]]; then
  missing=$(wc -l <"$hay.miss" | tr -d ' ')
  rm -f "$hay.miss"
fi
if ((missing > 0)); then
  echo "$missing stale identifier(s)"
  fail=1
else
  echo "ok      identifiers   every checked identifier exists in the workspace"
fi

# ---- 4. the README's form -----------------------------------------------
# The README is the index to what exists and how to reach it
# (note 13 at decda84e): the tour is one line per verb — a
# comment-only line is a group header after a blank line, never a
# continuation of a verb line —
# and the knob table is complete: every ACQ_* the crates read outside
# tests has a row. The tour's verbs and flags are pinned by
# acquisition-cli/tests/readme_tour.rs against the binary.
#
# Outside tests means the code a build ships: not a crate's `tests/`,
# not an item a column-0 `#[cfg(test)]` guards in `src/` (a `mod …;`
# line, or a block to its closing column-0 `}`), and not `tools/`. A
# knob read only there is development's, and its read site's doc is its
# home; the README is the users'. The convention a test-only file
# of `src/` follows: it lives under a `tests/` directory, as
# `ratelimit.rs` includes `ratelimit/tests/spec.rs`, so this check skips
# it by its path. The `#[cfg(test)] mod name;` line that includes it is
# not resolved to a file, and the refusal names the convention.
tour_bad=$(awk '/^```sh/{f=1; prev=""; next} /^```/{f=0; next} f{ if ($0 ~ /^[[:space:]]*#/ && prev !~ /^[[:space:]]*$/) print "        line "NR": "$0; prev=$0 }' README.md)
if [[ -n $tour_bad ]]; then
  printf 'TOUR    %-18s a comment line continues a verb line — one line per verb, the rest is its --help:\n%s\n' README.md "$tour_bad"
  fail=1
else
  echo "ok      tour          one line per verb"
fi
code_knobs=$(find crates -name '*.rs' -not -path '*/tests/*' -not -path '*/target/*' -exec awk '
    FNR == 1 { skip = 0; attr = 0 }
    attr { attr = 0; if ($0 ~ /;[[:space:]]*$/) next; skip = 1; next }
    /^#\[cfg\(test\)\]/ { attr = 1; next }
    skip { if ($0 ~ /^}/) skip = 0; next }
    { print }' {} + \
  | grep -oE '"ACQ_[A-Z_]+"' | tr -d '"' | sort -u \
  | grep -vE '^ACQ_(CONTRACT_REVISION|SEARCH_BUILD)$')
readme_knobs=$(grep -oE 'ACQ_[A-Z_]+' README.md | sort -u)
missing_knobs=$(comm -23 <(printf '%s\n' "$code_knobs") <(printf '%s\n' "$readme_knobs") | tr '\n' ' ')
if [[ -n $missing_knobs ]]; then
  printf 'KNOB    %-18s read in the crates, no row in the knob table: %s— a knob a build ships has a row; a knob only tests read is read in a test-only file, which lives under a tests/ directory\n' README.md "$missing_knobs"
  fail=1
else
  echo "ok      knobs         every ACQ_* the crates read has a README row"
fi

# ---- 5. the clone's hooks --------------------------------------------------
# Unset, git reads the empty .git/hooks and a commit keeps the trailer it
# was written with.
if [[ $(git config --get core.hooksPath || true) == .githooks ]]; then
  printf 'ok      %-13s core.hooksPath is .githooks: the hooks write the trailer and refuse an agent'"'"'s commit that names no assistant\n' hooks
else
  echo "note    hooks         core.hooksPath is not .githooks, so the commit hooks do not run: git config core.hooksPath .githooks (AGENTS.md)"
fi

# ---- 6. document paths -----------------------------------------------------
# A backticked *.md name in the governed files names a document that
# exists — from the root, from the citing file's directory, or as the
# tail of a tracked path — unless it is written as history (`<path>` at
# `<hash>`, whose path 2b holds to that commit). The identifier scan
# reads code names and skips a document's, so a deleted document named
# in the review checklist would pass it. Not
# read: the roadmap, whose briefs and dated notes tell deletions as their
# story, except its plan, `roadmap/README.md`,
# which every step reads first, and the search slice's ledger and
# digest, whose heads give the commit each of their pointers is read at. Three names are of no file in this tree, by design: RePoE's
# licence, a seat run's debrief, and a live run's friction notes.
if ! paths=$(python3 -I - "$AT_HASH" "${governed[@]}" <<'PY'
import os, re, subprocess, sys
at, roots = sys.argv[1], sys.argv[2:]
LEAD = r"(?:\s|//[!/]?|#)*"   # as 2b's citations
tok = re.compile(r"`([^`\s:]+\.md)`")
history = re.compile(r",?" + LEAD + r"(?:whole" + LEAD + r")?" + at)
DATED = {"search/LEDGER.md", "search/DIGEST.md"}
NOT_HERE = {"LICENSE.md", "DEBRIEF.md", "friction.md"}
# Tracked and present: `git ls-files` still lists a deletion not yet
# staged.
tracked = [t for t in subprocess.run(["git", "ls-files"], capture_output=True, text=True, check=True).stdout.splitlines()
           if os.path.exists(t)]
tails = {"/".join(t.split("/")[i:]) for t in tracked for i in range(t.count("/") + 1)}
KINDS = (".rs", ".sh", ".py", ".md")   # this scan's own, never CITED_KINDS: a manifest names generated files
def files():
    for r in roots:
        if r == "roadmap": yield "roadmap/README.md"; continue   # its plan alone (the header)
        if r in DATED: continue
        if os.path.isfile(r):
            if r.endswith(KINDS): yield r
            continue
        for d, ds, fs in os.walk(r):
            ds[:] = sorted(x for x in ds if x != "target")
            yield from (os.path.join(d, f) for f in sorted(fs) if f.endswith(KINDS))
n = 0; bad = []
for f in files():
    text = open(f, encoding="utf-8").read()
    for m in tok.finditer(text):
        name = m.group(1)
        if history.match(text, m.end()) or re.search(r"[<>*{}$]", name) or name in NOT_HERE: continue
        n += 1
        if not (os.path.exists(name) or os.path.exists(os.path.join(os.path.dirname(f), name)) or name in tails):
            bad.append(f"PATH    {f}:{text.count(chr(10), 0, m.start()) + 1} `{name}` names no document in this tree: point at its home, or cite it as `<path>` at `<commit>`")
print("\n".join(bad) if bad else f"ok      {'paths':<13} {n} document names, each one in this tree or cited at its commit")
sys.exit(1 if bad else 0)
PY
); then fail=1; fi
printf '%s\n' "$paths"

# ---- 7. goldens ------------------------------------------------------------
# A golden is `<crate>/tests/goldens/<stem>/<name>.txt`, written by
# `golden(file!(), "<name>", …)` in `<crate>/tests/<stem>.rs` (C122, the
# CLI's test harness): one with no such call is an orphan, a transcript
# no test reads, which no regeneration updates.
if ! goldens=$(python3 -I - <<'PY'
import glob, os, re, sys
bad = []; n = 0
for g in sorted(glob.glob("crates/*/tests/goldens/*/*.txt")):
    n += 1
    stem, name = os.path.basename(os.path.dirname(g)), os.path.splitext(os.path.basename(g))[0]
    test = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(g))), stem + ".rs")
    text = open(test, encoding="utf-8").read() if os.path.isfile(test) else ""
    if not re.search(r'golden\(\s*file!\(\),\s*"' + re.escape(name) + '"', text):
        bad.append(f'GOLDEN  {g} is named by no golden(file!(), "{name}", …) in {test}: delete it, or name it there')
print("\n".join(bad) if bad else f"ok      {'goldens':<13} {n} goldens, each named by its test file")
sys.exit(1 if bad else 0)
PY
); then fail=1; fi
printf '%s\n' "$goldens"

# ---- 8. the gate's stages --------------------------------------------------
# `AGENTS.md`, "Quality gate", names the stages in the sentence that
# begins "Its stages, in order:", each ticked, to the sentence's full
# stop; `tools/gate.sh` runs the full list from its one `names=(…)`
# line. The two drift silently: a stage added to the script and not to
# the entry point is a stage no session knows it runs.
if ! stages=$(python3 -I - <<'PY'
import re, sys
agents, gate = open("AGENTS.md", encoding="utf-8").read(), open("tools/gate.sh", encoding="utf-8").read()
said = re.findall(r"Its stages, in order:([^.]*)\.", agents)
ran = re.findall(r"(?m)^names=\(([^)]*)\)$", gate)
if len(said) != 1 or len(ran) != 1:
    print(f'STAGES  AGENTS.md has {len(said)} sentences beginning "Its stages, in order:", and tools/gate.sh {len(ran)} names=(…) lines: each has one, so the two can be compared')
    sys.exit(1)
said, ran = re.findall(r"`([^`]+)`", said[0]), ran[0].split()
if said != ran:
    print(f"STAGES  AGENTS.md says the stages are {' '.join(said)}; tools/gate.sh runs {' '.join(ran)}: make the sentence after \"Its stages, in order:\" name the script's names=(…), in its order")
    sys.exit(1)
print(f"ok      {'stages':<13} {len(ran)} stages, AGENTS.md naming the gate's own, in its order")
PY
); then fail=1; fi
printf '%s\n' "$stages"

# ---- 9. working papers -----------------------------------------------------
# A step's brief and its saved reviews stand until its close, whose commit
# deletes them (C178, the close commit): kept, they filled a search for
# an older ruling's id. A close is a commit whose message holds the line
# `Step: <id>`.
#
# A paper's name gives its step, by one grammar, which the cold-review
# skill counts and saves by:
#
#   <step>.md               a brief
#   <step>-<hex>.md         the review of its build
#   <step>-fixes-<hex>.md   the review of a fix round
#   <step>-brief-<hex>.md   the review of its brief
#
# <hex> is the reviewed commit, 7 to 9 digits. A step's id is lowercase
# letters, digits and hyphens, so a pattern reads it as itself (the
# skill's line takes it whole), and it never ends in `-fixes` or
# `-brief`, numbered or not: the review of such a step's build would read
# as another step's round. A name outside the grammar is refused, since
# its step could never be found closed.
#
# KEPT holds what is no open step's own paper, or outlives its step: a
# design that open issues are still to be built from, a draft that waits
# for the owner. Each names the issue it waits on, and is refused once a
# commit's subject says `(closes #<n>)` for that issue.
#
# History is read, so a clone without all of it is refused, as the cited
# commits (2b) refuse it: there a closed step would look open.
if ! papers=$(python3 -I - <<'PY'
import os, re, subprocess, sys
BRIEFS, REVIEWS = "roadmap/briefs/", "roadmap/reviews/"
STANDING = {BRIEFS + n for n in ("TEMPLATE.md", "REVIEW-PROMPT.md", "BRIEF-REVIEW-PROMPT.md")}
KEPT = {
    BRIEFS + "43-prune-ruling.md": 43,
    REVIEWS + "43-prune-ruling-042b3cc1.md": 43,
    BRIEFS + "desktop-design.md": 302,
    BRIEFS + "desktop-refresh.md": 582,
    BRIEFS + "desktop-refresh-decisions.md": 582,
    REVIEWS + "desktop-refresh-brief-4e98f8f32.md": 582,
    BRIEFS + "place-design.md": 473,
}
git = lambda *a: subprocess.run(["git", *a], capture_output=True, text=True, check=True).stdout
if git("rev-parse", "--is-shallow-repository").strip() != "false":
    print("PAPERS  this clone does not hold the whole history, so no step can be seen to have closed: git fetch --unshallow (in CI, fetch-depth: 0)")
    sys.exit(1)
steps, issues = {}, {}   # what closed, and the newest commit that closed it
for entry in git("log", "--format=%H%x00%B%x01").split("\x01"):
    if "\0" not in entry: continue
    commit, message = entry.strip().split("\0", 1)
    for step in re.findall(r"(?m)^Step: (\S+)$", message): steps.setdefault(step, commit[:9])
    for closed in re.findall(r"\(closes ([^)]*)\)", message.split("\n", 1)[0]):
        for n in re.findall(r"#(\d+)", closed): issues.setdefault(int(n), commit[:9])
# Untracked files too: a paper is refused before it is staged.
papers = sorted({p for p in git("ls-files", "--cached", "--others", "--exclude-standard", "--", BRIEFS, REVIEWS).splitlines()
                 if os.path.exists(p)} - STANDING)
CITE = "cite it as `<path>` at `<commit>`"
bad = []
for p in papers:
    if p in KEPT:
        if KEPT[p] in issues:
            bad.append(f"{p} was kept for #{KEPT[p]}, which {issues[KEPT[p]]} closes: delete it and its line in KEPT (tools/docs-check.sh); {CITE}")
        continue
    m = re.fullmatch(r"roadmap/briefs/([^/]+)\.md|roadmap/reviews/([^/]+?)(?:-fixes|-brief)?-[0-9a-f]{7,9}\.md", p)
    if not m:
        bad.append(f"{p} names no step: a brief is `<step>.md`, a review `<step>-<hex>.md`, `<step>-fixes-<hex>.md` or `<step>-brief-<hex>.md`, <hex> 7 to 9 digits of the reviewed commit")
        continue
    step = m[1] or m[2]
    if not re.fullmatch(r"[a-z0-9-]+", step):
        bad.append(f"{p} names the step `{step}`, and a step's id is lowercase letters, digits and hyphens alone: any other character may mean something to the pattern that lists a step's reviews; give the step another id")
    elif re.search(r"-(fixes|brief)(-?\d+)?$", step):
        bad.append(f"{p} names the step `{step}`, and a step's id never ends in `-fixes` or `-brief`, numbered or not: a review of its build would read as another step's round; give the step another id, or the review its step's name and one round word")
    elif step in steps:
        bad.append(f"{p}: its step closed in {steps[step]} (`Step: {step}`): the close deletes it; {CITE}")
bad += [f"KEPT (tools/docs-check.sh) names {p}, which is not in the tree: take its line out" for p in KEPT if p not in papers]
print("\n".join("PAPERS  " + b for b in bad) if bad
      else f"ok      {'papers':<13} {len(papers)} briefs and saved reviews: {len(papers) - len(KEPT)} of open steps, {len(KEPT)} kept for an open issue")
sys.exit(1 if bad else 0)
PY
); then fail=1; fi
printf '%s\n' "$papers"

exit $fail
