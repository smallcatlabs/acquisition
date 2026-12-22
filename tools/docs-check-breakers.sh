#!/usr/bin/env bash
# docs-check-breakers.sh — proves docs-check.sh refuses what it claims to,
# by breaking a document and watching it refuse: the road's shape
# (§1), the registry's count of cross-cutting rulings, its uncited
# scan and its retired lines (§2), the registry's history scan (§2) and the cited commits (§2b), which read a commit written as
# history through one matcher, and the history citations (§2b), each
# path as it was at its commit, the document paths (§6), and the stale
# identifiers (§3) as they read the skills and the glossary, a path
# matched whole, the knob
# table (§4), the goldens (§7), the gate's stage list (§8) and the
# working papers (§9). The
# dependency guard's cases and the group rule's are with
# their checks in `arch-check-breakers.sh`; the two suites do not cross.
#
# A refusal is evidence only when it names the property, so each case
# states the words the check must print. An edit that does not apply
# fails the suite instead of passing as a refusal. Every case restores
# the files it touched from copies and compares them byte for byte —
# never `git checkout`, which discards uncommitted work — and a trap
# restores on any exit. Run it when a check is added to docs-check.sh,
# not in the gate: it runs the check once per case.
set -uo pipefail
cd "$(dirname "$0")/.."

# The paper cases, the golden case and the knob cases write, and every
# restore removes, these files: a file already there is someone's, so
# the suite refuses to start.
golden_breaker=crates/acquisition-cli/tests/goldens/seat_faults/zz_breaker.txt
knob_src=crates/acquisition-daemon/src/zz_breaker.rs
knob_test=crates/acquisition-daemon/src/tests/zz_breaker.rs
# process-537 is a step whose close is in this history, zz-breaker one no
# commit closes. A directory git emptied is made again, and removed.
closed_brief=roadmap/briefs/process-537.md
open_brief=roadmap/briefs/zz-breaker.md
round_briefs=(roadmap/briefs/zz-breaker-{fixes,brief,fixes-2}.md)
odd_briefs=(roadmap/briefs/zz{.breaker,_breaker,-Breaker}.md)
reviews=()
for r in process-537{,-brief,-fixes}-0000000 zz-breaker{,-brief,-fixes}-0000000 zz-breaker{,-fixes-2-0000000,-fixes2-0000000,-0000000000} zz.breaker-0000000; do reviews+=("roadmap/reviews/$r.md"); done
for f in "$closed_brief" "$open_brief" "${round_briefs[@]}" "${odd_briefs[@]}" "${reviews[@]}" "$golden_breaker" "$knob_src" "$knob_test"; do
  if [[ -e $f ]]; then echo "refusing to start: $f exists, and the suite would delete it"; exit 2; fi
done
scratch=$(mktemp -d "${TMPDIR:-/tmp}/acq-docs-breakers.XXXXXX")
files=(AGENTS.md GLOSSARY.md decisions/plans.md REVIEW-CHECKLIST.md .claude/skills/seat/SKILL.md roadmap/README.md search/README.md deny.toml tools/gate.sh tools/docs-check.sh .github/workflows/weekly.yml)
for f in "${files[@]}"; do mkdir -p "$scratch/keep/$(dirname "$f")"; cp "$f" "$scratch/keep/$f"; done
restore() {
  local f
  for f in "${files[@]}"; do
    cp "$scratch/keep/$f" "$f"
    cmp -s "$scratch/keep/$f" "$f" || { echo "RESTORE FAILED: $f"; exit 2; }
  done
  run_in=.
  rm -f "$closed_brief" "$open_brief" "${round_briefs[@]}" "${odd_briefs[@]}" "${reviews[@]}" "$golden_breaker" "$knob_src" "$knob_test"
  rmdir roadmap/reviews 2>/dev/null || true
}
trap 'restore; rm -rf "$scratch"' EXIT

# ---- the harness -----------------------------------------------------------
pass=0; failed=0
run_in=.   # the checkout the check runs in; a case's setup may name another
# The refusal's first line, cut to 90 characters, never inside one: `cut -c`
# cuts bytes under the C locale, and half an em dash makes the saved output
# binary to grep.
clip() { python3 -Ic 'import sys; print(sys.stdin.readline().rstrip("\n")[:90])'; }
run_case() {  # run_case <name> <refuse|pass|lacks> <pattern the output must contain, or lack> <setup...>
  local name=$1 want=$2 pattern=$3; shift 3
  local out status
  if ! "$@" 2>"$scratch/setup.err"; then
    printf 'FAIL    %-52s the breaker did not apply: %s\n' "$name" "$(head -c 200 "$scratch/setup.err")"; failed=$((failed+1)); restore; return
  fi
  out=$(cd "$run_in" && tools/docs-check.sh 2>&1); status=$?
  if [[ $want == lacks && $status -eq 0 && $out != *"$pattern"* ]]; then
    printf 'ok      %-52s %s: %s\n' "$name" "$want" "$pattern"; pass=$((pass+1))
  elif [[ $want == refuse && $status -ne 0 && $out == *"$pattern"* ]] \
     || [[ $want == pass && $status -eq 0 && $out == *"$pattern"* ]]; then
    printf 'ok      %-52s %s: %s\n' "$name" "$want" "$(grep -m1 -F "$pattern" <<<"$out" | clip)"; pass=$((pass+1))
  else
    printf 'FAIL    %-52s wanted %s with "%s"; exit %d, got:\n%s\n' "$name" "$want" "$pattern" "$status" "$(grep -vE '^(ok|note|near) ' <<<"$out" | sed 's/^/          /')"
    failed=$((failed+1))
  fi
  restore
}
none() { :; }

run_case 'clean tree'                                            pass   'none carrying a history marker' none

echo '== the registry: an entry carries no history (the entry rule)'
entry() {  # entry <old> <new>: an exact-once substitution in C41's entry
  python3 - "$1" "$2" <<'PY'
import pathlib, sys
p = pathlib.Path('decisions/plans.md'); s = p.read_text()
line = next(l for l in s.splitlines() if l.startswith('- **C41 '))
assert line.count(sys.argv[1]) == 1, 'edit anchor not found once in C41: ' + sys.argv[1][:60]
p.write_text(s.replace(line, line.replace(sys.argv[1], sys.argv[2])))
PY
}
W='a fused read. *Why:*'
HEXWORD=abcdef; HEXWORD+=a   # a hash of hex letters alone, built so the cited-commit scan of tools/ never reads it
run_case 'a date'                                                refuse 'carries a date'          entry "$W" 'a fused read, as of 2026-09-03. *Why:*'
run_case 'a commit'                                              refuse 'carries a commit'        entry "$W" 'a fused read (at 16bba23e). *Why:*'
run_case 'a commit of hex letters alone'                          refuse 'carries a commit'        entry "$W" "a fused read (at \`$HEXWORD\`). *Why:*"
run_case 'an owner quote'                                        refuse "carries an owner's quote"   entry "$W" 'a fused read (owner: "agreed"). *Why:*'
run_case 'a parenthesis naming the owner as the source'          refuse "carries an owner's quote"   entry "$W" 'a fused read (the owner, #166). *Why:*'
run_case "the owner's word and its quotation"                   refuse "carries an owner's quote"   entry "$W" "a fused read, the owner's word: \"yes\". *Why:*"
run_case "the owner's ruling as the reason"                     refuse "carries an owner's quote"   entry "$W" "a fused read. *Why:* the owner's ruling; and"
run_case "a sentence: under the owner's delegation"             refuse "carries an owner's quote"   entry "$W" "a fused read. Under the owner's delegation. *Why:*"
run_case "the owner's word opening a sentence"                 refuse "carries an owner's quote"   entry "$W" 'a fused read. The owner'"'"'s word: "yes". *Why:*'
run_case 'a parenthesis naming the owner, capitalised'           refuse "carries an owner's quote"   entry "$W" 'a fused read (The Owner, #166). *Why:*'
run_case 'his words quoted, capitalised'                         refuse "carries an owner's quote"   entry "$W" 'a fused read. His words: "as drafted". *Why:*'
run_case 'his words quoted'                                      refuse "carries an owner's quote"   entry "$W" 'a fused read, in his words "as drafted". *Why:*'
run_case 'his name'                                              refuse "carries an owner's quote"   entry "$W" 'a fused read, as Tom asked. *Why:*'
run_case 'the owner named as a party is no quote'                pass   'none carrying a history marker' entry "$W" "a fused read, and the owner rules the rest; a fourth is the owner's word, quoted in the commit, under the owner's delegation. *Why:*"
run_case 'the word verbatim'                                     refuse 'carries "verbatim"'      entry "$W" 'a fused read, quoted verbatim. *Why:*'
run_case 'Amended'                                               refuse 'carries "Amended"'       entry "$W" 'a fused read. Amended after the seat. *Why:*'
run_case 'Decided'                                               refuse 'carries "Decided"'       entry "$W" 'a fused read. Decided by the session. *Why:*'
run_case 'Ruled'                                                 refuse 'carries "Ruled"'         entry "$W" 'a fused read. Ruled at the harvest. *Why:*'
run_case 'a seat call number'                                    refuse 'carries a call number'   entry "$W" 'a fused read (cli-opus call 26). *Why:*'
run_case 'a lowercase "ruled first" and a count are no history'  pass   'none carrying a history marker' entry "$W" 'a fused read, ruled first over 3,347 tabs. *Why:*'

echo "== the road is an order of issues and holds no line of its own (C180, the road's order)"
# Each case appends to the road as it stands, which the gate holds valid.
road_lines() { printf '%s\n' "$@" >>roadmap/README.md; }
road_head()  { { echo 'Now: nothing is in flight.'; cat "$scratch/keep/roadmap/README.md"; } >roadmap/README.md; }
run_case 'an issue added to the road by its number'              pass   'ok      road'            road_lines '- #999999'
run_case 'a sentence in the road'                                refuse 'is no issue line'        road_lines 'The window ships in the next release.'
run_case 'words after an issue'"'"'s number'                         refuse 'is no issue line'        road_lines '- #999999 skip this until the release'
run_case 'an issue named twice in the road'                      refuse 'names #999999 a second time' road_lines '- #999999' '- #999999'
run_case 'a line above the road'"'"'s head'                          refuse "is not the head's"       road_head

echo '== the registry: the count of cross-cutting rulings, and a ruling a workflow cites'
# The ids are built here, so the citation scan of tools/ never reads them.
NEW=C; NEW+=9990
cross_entry() {  # one more cross-cutting ruling than the count allows
  python3 - "$NEW" <<'PY'
import pathlib, sys
p = pathlib.Path('AGENTS.md'); s = p.read_text(); a = '\n## Principles\n'
assert s.count(a) == 1, 'no one Principles heading'
p.write_text(s.replace(a, f'- **{sys.argv[1]} — A breaker\'s ruling.** *Why:* it is one too many. *Pinned:* nothing yet.\n' + a))
PY
}
run_case 'one cross-cutting ruling over the count'                refuse 'always-loaded decisions >' cross_entry
area_entry() {  # one more plans ruling, above its "Not doing"
  python3 - "$NEW" <<'PY'
import pathlib, sys
p = pathlib.Path('decisions/plans.md'); s = p.read_text(); a = '\n## Not doing\n'
assert s.count(a) == 1, 'no one Not doing heading in plans'
p.write_text(s.replace(a, f'- **{sys.argv[1]} — A breaker\'s ruling.** *Why:* it is cited once. *Pinned:* nothing yet.\n' + a))
PY
}
cited_by_workflow() { area_entry && printf '# %s is cited here alone.\n' "$NEW" >>.github/workflows/weekly.yml; }
run_case 'a ruling nothing cites is reported'                    pass   "$NEW"                    area_entry
run_case 'a ruling cited only from a workflow is cited'          lacks  "$NEW"                    cited_by_workflow

echo '== the registry: a cited id is an entry or a retired line (the retired rule, tools/bothy.py)'
# A retired line opens as an entry does; under "Retired" it is no entry,
# and its id stays known. Neither is an id nothing defines. The count is
# read off the clean tree, so a retirement in the tree moves no case.
retired_now=$(tools/docs-check.sh 2>&1 | sed -nE 's/^ok +registry +[0-9]+ decisions and ([0-9]+) retired,.*/\1/p')
retired_line() {  # NEW retired under plans' "Retired", the foot of the file
  grep -qx '## Retired' decisions/plans.md &&
    printf -- '- **%s — A breaker'"'"'s ruling.** *Held by:* `tools/docs-check-breakers.sh`.\n' "$NEW" >>decisions/plans.md
}
cite_new() { printf 'A row held by %s.\n' "$NEW" >>REVIEW-CHECKLIST.md; }
retired_and_cited() { retired_line && cite_new; }
run_case 'a retired line is counted as retired'                    pass   "and $((retired_now + 1)) retired, none carrying" retired_line
run_case 'a retired line is no entry, so never uncited'            lacks  "$NEW"                    retired_line
run_case 'a cited retired id is known'                             lacks  'UNKNOWN'                  retired_and_cited
run_case 'a cited id neither entered nor retired'                  refuse 'neither an entry nor a retired line' cite_new

echo '== a commit written as history: one matcher for both scans (the outside review of 484fce3b, finding 2)'
H7=fedcba; H7+=f     # a hash of letters, and one of nine, built here so the scans of tools/ never read them
H9=fedcba; H9+=fed
checklist() { printf '%s\n' "$1" >>REVIEW-CHECKLIST.md; }   # a line appended to a governed document
run_case 'an entry: at, letters alone, no backticks'             refuse 'carries a commit'        entry "$W" "at compile (at $H7). *Why:*"
run_case 'an entry: at, nine letters in backticks'               refuse 'carries a commit'        entry "$W" "at compile (at \`$H9\`). *Why:*"
run_case 'a document: at, letters alone, no backticks'           refuse "\`$H7\` is not in this history" checklist "A note at $H7."
run_case 'a document: at, nine letters in backticks'             refuse "\`$H9\` is not in this history" checklist "A note at \`$H9\`."
# A manifest's comment is read as a document's is (scans that read only
# *.rs, *.sh, *.py and *.md would read no root manifest).
manifest() { printf '%s\n' "$1" >>deny.toml; }
run_case 'a root manifest: at, letters alone, in backticks'      refuse "\`$H7\` is not in this history" manifest "# A note at \`$H7\`."
# Wrapped after "at": a line break, and a comment's leader, between "at"
# and the hash, which a scan line by line misses, passing a dead hash.
run_case 'a document: wrapped after at, a dead hash'             refuse "\`$H7\` is not in this history" checklist "A note at"$'\n'"$H7."
run_case 'a manifest: wrapped after at, behind its leader'       refuse "\`$H9\` is not in this history" manifest "# A note at"$'\n'"# $H9."

echo '== a history citation names the path as it was at its commit (the governance design'"'"'s second read trial)'
paper() { mkdir -p "$(dirname "$1")" && printf '%s\n' "${2:-A paper.}" >"$1"; }
# Built with escaped backticks, so the source never holds a citation the
# scan of tools/ would read.
run_case 'the path as it is now, not as it was'                  refuse 'search/OBSERVATIONS.md` is not at 453a4429' checklist "The list is \`search/OBSERVATIONS.md\` at \`453a4429\`."
run_case 'the same, written "whole at"'                          refuse 'search/OBSERVATIONS.md` is not at 453a4429' checklist "The list is \`search/OBSERVATIONS.md\` whole at \`453a4429\`."
run_case 'the path as it was there'                              pass   'ok      citations'      checklist "The list is \`spikes/rust-playground/search/OBSERVATIONS.md\` at \`453a4429\`."
run_case 'wrapped after at: the path as it is now'               refuse 'search/OBSERVATIONS.md` is not at 453a4429' checklist "The list is \`search/OBSERVATIONS.md\` at"$'\n'"\`453a4429\`."
# A `^` is the commit's parent: a file is cited at the commit before the
# one that deleted it, and never read at the deletion itself.
DELETED='spikes/rust-playground/search/repoe/data/trade-stat-coverage.csv'
run_case 'a deleted file at the deletion'"'"'s parent'               pass   'ok      citations'      checklist "The coverage was \`$DELETED\` at \`c756bd38^\`."
run_case 'the same at the deletion itself'                       refuse "$DELETED\` is not at c756bd38:" checklist "The coverage was \`$DELETED\` at \`c756bd38\`."
# The roadmap is read under the cited commits' two exclusions alone: its
# plan is read, a saved
# review, an outside model's answer verbatim, is not.
roadmap() { printf '%s\n' "$1" >>roadmap/README.md; }
review()  { paper roadmap/reviews/zz-breaker-0000000.md "$1"; }
run_case 'the roadmap'"'"'s plan: the path as it is now'           refuse 'roadmap/README.md:' roadmap "The list is \`search/OBSERVATIONS.md\` at \`453a4429\`."
run_case 'a saved review: not read'                              pass   'ok      citations'      review "The list is \`search/OBSERVATIONS.md\` at \`453a4429\`."

echo '== a document name names a file in this tree (the outside review of 202e4659, finding 2)'
run_case 'a bare deleted document in the review checklist'       refuse 'LIVE-TESTING.md` names no document in this tree' checklist "Read \`LIVE-TESTING.md\` first."
run_case 'the same, cited at the commit that held it'            pass   'ok      paths'          checklist "Read \`LIVE-TESTING.md\` at \`b6197a82\` first."
# The roadmap's plan is read, its briefs are not.
run_case 'a bare deleted document in the roadmap'"'"'s plan'         refuse 'PATH    roadmap/README.md:' roadmap "Read \`LIVE-TESTING.md\` first."
# A deletion not yet staged: `git ls-files` still lists the file, so a
# pointer to it would pass by that list alone. The
# research-track skill names it; the copy restores it.
unstaged_deletion() { rm search/README.md; }
run_case 'a document deleted, the deletion not staged'           refuse 'search/README.md` names no document in this tree' unstaged_deletion

echo '== a skill names only tests and tools that exist (step 1d put the skills in the scan)'
skill() {  # skill <old> <new>: an exact-once substitution in the seat skill
  python3 - "$1" "$2" <<'PY'
import pathlib, sys
p = pathlib.Path('.claude/skills/seat/SKILL.md'); s = p.read_text()
assert s.count(sys.argv[1]) == 1, 'edit anchor not found once: ' + sys.argv[1][:60]
p.write_text(s.replace(sys.argv[1], sys.argv[2]))
PY
}
# The new names are built here: this file is in the scan's haystack, and
# a name written out in it would be found there.
N=flaws
run_case 'a skill names a test that does not exist'              refuse 'STALE   .claude/skills/seat/SKILL.md' skill 'tests/seat_faults.rs`' "tests/seat_$N.rs\`"
run_case 'a skill names a tool that does not exist'              refuse 'STALE   .claude/skills/seat/SKILL.md' skill '`seat-mcp.py`' "\`seat-mcp-$N.py\`"

glossary() { printf '%s\n' "$1" >>GLOSSARY.md; }
run_case 'the glossary names a tool that does not exist'         refuse 'STALE   GLOSSARY.md' glossary "- **x**: held by \`tools/gate-$N.sh\`."
# A path is matched whole: a name inside another file's name is no file.
run_case 'the glossary names a path that is the tail of another'  refuse 'STALE   GLOSSARY.md        `tools/ate.sh`' glossary "- **x**: held by \`tools/ate.sh\`."

echo '== a knob only tests read lives in a test-only file under tests/ (#118)'
# The file need not be compiled: the check reads the crates' sources by
# path. A test-only file outside `tests/` is read as shipped code, and the
# refusal names the convention that moves it.
knob_read() { printf '//! A test-only helper.\nfn cases() { std::env::var("ACQ_ZZ_BREAKER").ok(); }\n' >"$1"; }
run_case 'a knob read in a test-only file outside tests/'        refuse 'which lives under a tests/ directory' knob_read "$knob_src"
run_case 'the same file under src/tests/'                        pass   'every ACQ_* the crates read has a README row' knob_read "$knob_test"

echo '== a golden is named by its test file (C122)'
orphan() { printf '# an orphan\n' >"$golden_breaker"; }
run_case 'a golden no golden( call names'                        refuse "GOLDEN  $golden_breaker" orphan
run_case 'every golden named'                                    pass   'goldens, each named by its test file' none

echo '== the gate'"'"'s stage list in AGENTS.md is the script'"'"'s, in order'
agents_stages() {  # agents_stages <old> <new>: an exact-once substitution in the sentence
  python3 - "$1" "$2" <<'PY'
import pathlib, re, sys
p = pathlib.Path('AGENTS.md'); s = p.read_text()
m = re.search(r"Its stages, in order:[^.]*\.", s)
assert m and m.group(0).count(sys.argv[1]) == 1, 'edit anchor not found once in the sentence: ' + sys.argv[1]
p.write_text(s[:m.start()] + m.group(0).replace(sys.argv[1], sys.argv[2]) + s[m.end():])
PY
}
swapped() { agents_stages '`fmt` `diff`' '`diff` `fmt`'; }
gate_gains() {
  python3 - <<'PY'
import pathlib, re
p = pathlib.Path('tools/gate.sh'); s = p.read_text()
line = re.compile(r'(?m)^names=\((.*) tree\)$')
assert len(line.findall(s)) == 1, 'no one names=( line ending in tree'
p.write_text(line.sub(lambda m: 'names=(' + m.group(1) + ' zzbreaker tree)', s))
PY
}
# The refusal's words are read from the script's own list, `fmt` and
# `diff` swapped, so a stage added to the gate never leaves this case
# expecting the list as it was.
said_swapped=$(sed -nE 's/^names=\((.*)\)$/\1/p' tools/gate.sh | sed 's/ fmt diff / diff fmt /')
run_case 'AGENTS.md names two stages out of order'               refuse "AGENTS.md says the stages are $said_swapped;" swapped
run_case 'the script gains a stage AGENTS.md does not name'      refuse 'artifacts zzbreaker tree: make the sentence' gate_gains

echo '== a brief and a saved review leave the tree at their step'"'"'s close (C178)'
run_case 'a closed step'"'"'s brief'                                 refuse "$closed_brief: its step closed in 6d87ee6ed" paper "$closed_brief"
run_case 'an open step'"'"'s brief'                                  pass   'ok      papers'         paper "$open_brief"
for r in "${reviews[@]}"; do
  case $r in
    */process-537-*) run_case "a closed step's review, ${r##*/}"  refuse "$r: its step closed in 6d87ee6ed" paper "$r" ;;
    */zz-breaker.md|*-0000000000.md)
                     run_case "a name outside the grammar, ${r##*/}" refuse "$r names no step"    paper "$r" ;;
    *-fixes*2-*)     run_case "a round with a number, ${r##*/}"   refuse "$r names the step \`$(basename "$r" -0000000.md)\`, and a step's id never ends" paper "$r" ;;
    */zz.breaker-*)  run_case "a step's id with a dot, ${r##*/}"  refuse "$r names the step \`zz.breaker\`, and a step's id is lowercase" paper "$r" ;;
    *)               run_case "an open step's review, ${r##*/}"   pass   'ok      papers'         paper "$r" ;;
  esac
done
for b in "${round_briefs[@]}"; do
  run_case "a step named as a round, ${b##*/}"                   refuse "$b names the step"      paper "$b"
done
kept() {  # kept <issue> [paper]: the closed step's brief on the check's list, written or not
  python3 - "$closed_brief" "$1" <<'PY' && { [[ -z ${2-} ]] || paper "$2"; }
import pathlib, sys
p = pathlib.Path('tools/docs-check.sh'); s = p.read_text(); a = '\nKEPT = {\n'
assert s.count(a) == 1, 'no one KEPT list'
p.write_text(s.replace(a, a + f'    "{sys.argv[1]}": {sys.argv[2]},\n'))
PY
}
run_case 'a closed step'"'"'s brief kept for an open issue'          pass   'ok      papers'         kept 999999 "$closed_brief"
run_case 'the same, its issue closed'                            refuse "$closed_brief was kept for #537, which 6d87ee6ed closes" kept 537 "$closed_brief"
run_case 'a kept paper that is not in the tree'                  refuse "names $closed_brief, which is not in the tree" kept 999999
# No step under review leaves no `roadmap/reviews/` in a fresh checkout.
no_reviews() {
  git clone -q "file://$PWD" "$scratch/bare" && cp tools/docs-check.sh "$scratch/bare/tools/" && run_in=$scratch/bare &&
    git -C "$run_in" rm -rq --ignore-unmatch roadmap/reviews && sed -i.bak '/^    REVIEWS + /d' "$run_in/tools/docs-check.sh" && [[ ! -e $run_in/roadmap/reviews ]]
}
run_case 'a tree with no roadmap/reviews/'                       pass   'ok      papers'         no_reviews
for b in "${odd_briefs[@]}"; do
  run_case "a step's id outside its alphabet, ${b##*/}"         refuse "a step's id is lowercase letters" paper "$b"
done
# History cut short: a closed step would look open, so nothing passes.
shallow() {
  git clone -q --depth 1 "file://$PWD" "$scratch/shallow" && cp tools/docs-check.sh "$scratch/shallow/tools/" && run_in=$scratch/shallow
}
run_case 'a clone without the whole history'                     refuse 'PAPERS  this clone does not hold the whole history' shallow

echo '== the cold-review skill lists a step'"'"'s reviews by the same grammar'
# The skill's own line is run, its <step> filled in, in a repository of
# these files, and in one with no `roadmap/reviews/`.
line=$(sed -nE 's/^`(git ls-files roadmap\/reviews .*)`$/\1/p' .claude/skills/cold-review/SKILL.md)
listing() {  # listing <name> <what it prints, one name a line> <file>...
  local name=$1 want=$2 repo=$scratch/listing out; shift 2
  rm -rf "$repo"; git init -q "$repo"
  if (($#)); then mkdir -p "$repo/roadmap/reviews"; (cd "$repo/roadmap/reviews" && touch "$@" && git add .); fi
  out=$(cd "$repo" && bash -c "${line//<step>/search-484}" 2>&1 | sed 's|^roadmap/reviews/||')
  if [[ -n $line && $out == "$want" ]]; then printf 'ok      %s\n' "$name"; pass=$((pass+1))
  else printf 'FAIL    %s: wanted\n%s\n        got\n%s\n' "$name" "$want" "$out"; failed=$((failed+1)); fi
}
ours=(search-484-0000001.md search-484-brief-0000002.md search-484-fixes-000000003.md)
listing 'its three forms, and no other step'"'"'s or a saved prompt' "$(printf '%s\n' "${ours[@]}")" "${ours[@]}" \
  search-484-doors-0000004.md search-484-doors-brief-0000005.md search-4840-0000006.md x-search-484-0000007.md search-484-0000001-prompt.md
listing 'no roadmap/reviews/ is no review, and no error' ''

echo
printf '%d ok, %d failed\n' "$pass" "$failed"
((failed == 0))
