#!/usr/bin/env bash
# gate.sh — the quality gate as one command.
#
#   tools/gate.sh                 every stage, in the gate's order
#   tools/gate.sh --docs          the five stages that build no Rust, for a
#                                 change no test or build reads, which the
#                                 session establishes; when unsure, the
#                                 full gate
#   tools/gate.sh --only <stage>  one stage, by its name in the table
#
# Each stage runs bare, its output unfiltered, and its exit status is
# captured into its own slot: a stage piped through a filter reports the
# filter's exit. A failing stage does not stop the others, and a stage
# name the script does not know fails. The table at the end,
# `stage  rc  seconds`, is the verdict, and the script exits 1 when any
# stage failed, so a commit is gated on this script's exit alone.
#
# No stage runs the breaker scripts under `tools/`. CI runs most of them
# weekly, and on a push to `main` or a pull request that touches a path
# `.github/workflows/breakers.yml` lists. A change to a check, a hook or a
# tool that has one runs it before its push.
#
# A skip is no pass (C198). A stage that passes without running a check it
# holds, because what the check reads is absent here (`trade`'s four
# checks of the game's export, with no clone), writes one line naming
# what it skipped to the file `GATE_SKIPS` names; its row in the table
# carries those words after `skipped:`, and the last line says the gate
# is green with checks skipped. The exit is still the stages' alone.
#
# After its table, every run appends one line per stage to
# `runs/gate/verdicts.tsv`, under the gitignored `runs/`, so a stage can
# later be retired on its record: tab-separated, the UTC time the run
# started, `HEAD`'s short hash, `clean` or `dirty` (the working tree as
# the run found it), the selection as typed (`full`, `--docs`, `--only
# <stage>`), the stage, its exit status and its seconds. A record that
# cannot be written costs one line on stderr, never the verdict.
#
# The script unsets `ACQ_UPDATE_FIXTURES` before any stage: every golden
# regenerates when it is set at all, `0` and empty among its values, so a
# gate run in a shell that exports it would rewrite every golden and go
# green.
#
# C196 (the gate builds the docs; retired, its reason is this comment):
# the `doc` stage is `cargo doc` over the workspace's own crates with
# warnings denied, so a broken intra-doc link, a public doc naming a
# private item among them, fails the full gate before a push. A session
# pushes on a local green (C171, commit and push on green), and the
# links that broke were in doc comments nobody knew they had touched,
# which a rule to build them by hand cannot catch.
set -uo pipefail
cd "$(dirname "$0")/.."

unset ACQ_UPDATE_FIXTURES

names=(build test clippy winclippy doc fmt diff docs arch trade bothy features artifacts tree)
DOCS=(diff docs arch trade bothy)
VERDICTS=runs/gate/verdicts.tsv

# C197 (the test run's executables; retired, its reason is this comment):
# the stage hashes the executables a frontend spawns, a driver starts or a
# person launches, runs `cargo build --workspace`, and fails if the build
# compiled anything or any hash moved. A `--workspace` test run writes them
# as the plain build does (one feature graph for both, and an integration
# test in every binary's crate, so cargo writes each binary on a test run),
# so the build order owes no build after a test run (`AGENTS.md`), and this holds it at what the test run leaves on disk. It still
# performs the build, unless an executable could not be hashed before it,
# so a failing gate leaves the plain artifacts behind for any daemon
# started after it (C84, the artifact mismatch).
#
# Equality counts only between valid digests of the files cargo itself
# reports writing: a binary it reports at another path than the one hashed
# before the build (a configured or cross target) fails the stage by name,
# and so does a hash command that fails or answers no digest. On a Windows
# host cargo writes `acq.exe` and names it with backslashes; both sides are
# read as Git Bash names them, without the carriage return Python writes.
ARTIFACTS=(acq acqd acq-mcp acq-desktop)

# The SHA-256 of `$1`, or the stage's failure naming it.
artifact_hash() {
  local digest
  if ! digest=$(shasum -a 256 "$1" 2>/dev/null | cut -d' ' -f1) || [[ ! $digest =~ ^[0-9a-f]{64}$ ]]; then
    echo "gate: artifacts: no SHA-256 of $1 (absent, or the hash command failed)" >&2
    return 1
  fi
  echo "$digest"
}

artifacts() {
  local dir log json reported before=() digest a i rc path exe='' moved=0
  [[ ${OS-} == Windows_NT ]] && exe=.exe
  dir=$(cargo metadata --format-version 1 --no-deps |
    python3 -I -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])' | tr -d '\r') && [[ -n $dir ]] ||
    { echo "gate: artifacts: cargo metadata named no target directory" >&2; return 1; }
  dir=${dir//\\//}/debug
  for a in "${ARTIFACTS[@]}"; do
    digest=$(artifact_hash "$dir/$a$exe") || return 1
    before+=("$digest")
  done
  log=$(mktemp) && json=$(mktemp) || return 2
  cargo build --workspace --message-format=json 2>"$log" >"$json"
  rc=$?
  cat "$log" >&2
  if grep -E '^ *Compiling ' "$log" >/dev/null; then
    echo "gate: artifacts: the build compiled what the stages before it left behind:" >&2
    grep -E '^ *Compiling ' "$log" >&2
    moved=1
  fi
  reported=$(python3 -I -c '
import json, sys
for line in open(sys.argv[1]):
    m = json.loads(line) if line.startswith("{") else {}
    if m.get("reason") == "compiler-artifact" and m.get("executable") and "bin" in m["target"]["kind"]:
        print(m["target"]["name"], m["executable"])
' "$json" | tr -d '\r')
  rm -f "${log:?}" "${json:?}"
  for i in "${!ARTIFACTS[@]}"; do
    a=${ARTIFACTS[$i]}
    path=$(awk -v n="$a" '$1 == n { print substr($0, length(n) + 2) }' <<<"$reported")
    path=${path//\\//}
    if [[ $path != "$dir/$a$exe" ]]; then
      echo "gate: artifacts: cargo reports writing $a at '${path:-nowhere}', not the $dir/$a$exe this stage hashed: a configured or cross target writes elsewhere" >&2
      return 1
    fi
    digest=$(artifact_hash "$path") || return 1
    if [[ $digest != "${before[$i]}" ]]; then
      echo "gate: artifacts: $path changed under cargo build --workspace: a test run wrote another form of it, or never wrote it" >&2
      moved=1
    fi
  done
  if ((moved)); then
    echo "gate: artifacts: tools/gate.sh --only features names each package a test build compiles with other features; a binary with no integration-test target is never written by a test run" >&2
    ((rc)) || rc=1
  fi
  return "$rc"
}

# The `features` stage: the plain build's and the test build's feature
# graphs are equal, package by package, on every target a release builds.
# `artifacts` sees only this host's binaries, after a test run; this sees
# every target's graph and builds nothing. Equal graphs are not equal
# executables: `artifacts` holds those, a split caused by a profile
# difference and a binary with no integration-test target among them. A
# split is closed by a pin in the binary's crate, as `acquisition-mcp` and
# `acquisition-cli` hold.
#
# The targets are every triple `release.yml` names, anywhere in the file
# and in any YAML form, read as a token of a triple's shape
# (`<arch>-<vendor>-<os>[-<env>]`, the vendor `apple`, `pc` or `unknown`),
# so no structure is parsed and none can hide one; a file naming none
# fails the stage. The graphs are the workspace's, as the build and the
# test run are: a pin in one binary's crate unifies into every binary of
# the build, so `acq`'s rustix pin also closes the split Linux's `acqd`
# would have through keyring's zbus, which `-p acquisition-daemon` alone
# still shows and no stage builds.
RELEASE=.github/workflows/release.yml

# The release's targets, one a line, sorted and each once.
release_targets() {
  grep -oE '\b[a-z0-9_]+-(apple|pc|unknown)-[a-z0-9]+(-[a-z0-9]+)?\b' "$RELEASE" | sort -u
}

# Each package of the target's two feature graphs, `<name> <version>`,
# whose feature sets differ, with both: exit 1 when any does, and 2 when
# a graph could not be read, which is cargo's failure and no split.
feature_split() {
  local graphs rc
  graphs=$(mktemp -d) || return 2
  if ! cargo tree --workspace --target "$1" -e no-dev,features --prefix none --format '{p} {f}' >"$graphs/build" ||
    ! cargo tree --workspace --target "$1" -e features --prefix none --format '{p} {f}' >"$graphs/test"; then
    rm -rf "${graphs:?}"
    return 2
  fi
  python3 -I -c '
import re, sys
def graph(path):
    seen = {}
    for line in open(path):
        m = re.match(r"^(\S+) v(\S+)(?: \([^)]*\))? ?(\S*?)(?: \(\*\))?$", line.rstrip("\n"))
        if m:
            seen.setdefault(f"{m[1]} {m[2]}", set()).add(m[3])
    return seen
build, test = graph(sys.argv[1]), graph(sys.argv[2])
split = [p for p in sorted(build.keys() & test.keys()) if build[p] != test[p]]
for p in split:
    print(p + ": build " + " | ".join(sorted(build[p])) + "; test " + " | ".join(sorted(test[p])))
sys.exit(2 if not build or not test else 1 if split else 0)
' "$graphs/build" "$graphs/test"
  rc=$?
  rm -rf "${graphs:?}"
  return "$rc"
}

features() {
  local targets t out rc=0
  targets=$(release_targets)
  [[ -n $targets ]] || { echo "gate: features: $RELEASE names no target triple, so the release's targets are unknown and nothing would be checked" >&2; return 1; }
  echo "gate: features: the release's $(wc -l <<<"$targets" | tr -d ' ') targets: "$targets
  for t in $targets; do
    out=$(feature_split "$t")
    case $? in
      0) echo "gate: features: $t: the build and the test build agree" ;;
      1) echo "gate: features: $t: a test build compiles these packages with other features than the build, so a test run writes another binary (C84, the artifact mismatch); pin the features in the workspace's feature pins, the one block in crates/acquisition-cli/Cargo.toml:" >&2
         echo "$out" >&2; rc=1 ;;
      *) echo "gate: features: $t: cargo tree could not read the feature graphs (its words above): no comparison was made, and nothing here says a pin is due" >&2; rc=1 ;;
    esac
  done
  return "$rc"
}

# The `winclippy` stage: clippy for the Windows target on whatever host
# runs the gate (the owner's ruling), so a lint of `cfg(windows)` code,
# which the host's `clippy` never compiles, is seen before a push. It sees
# lints only: no test of that code runs, and nothing links, so the
# compilers and the archiver a build script calls for the target are
# `tools/windows-cc-stub.sh`, which writes each output it is named as an
# empty file. On a Windows host (`OS` is `Windows_NT` in every process
# there, Git Bash's included) cargo calls the native MSVC tools, and could
# not execute a shell script as a compiler. It builds into its own target
# directory, so the executables `artifacts` hashes are never touched. A
# toolchain installed before `rust-toolchain.toml` named the target may
# lack it: the stage then fails, never passing as one that did not run.
WINDOWS_TARGET=x86_64-pc-windows-msvc
winclippy() {
  local installed stub triple stubs=()
  if ! installed=$(rustup target list --installed 2>/dev/null) || ! grep -qx "$WINDOWS_TARGET" <<<"$installed"; then
    echo "gate: winclippy: the $WINDOWS_TARGET target is not installed for this toolchain, so the Windows lints cannot run: rustup target add $WINDOWS_TARGET" >&2
    return 1
  fi
  stub=$PWD/tools/windows-cc-stub.sh
  triple=${WINDOWS_TARGET//-/_}
  [[ ${OS-} == Windows_NT ]] || stubs=("CC_$triple=$stub" "CXX_$triple=$stub" "AR_$triple=$stub")
  env ${stubs[@]+"${stubs[@]}"} CARGO_TARGET_DIR=target/winclippy \
    cargo clippy --keep-going --workspace --all-targets --all-features --target "$WINDOWS_TARGET" -- -D warnings
}

# The `tree` stage: the working tree the gate's stages leave must be the
# one they found, tracked files and the untracked ones `.gitignore` does
# not hide, by content, so a golden already edited and rewritten again
# counts. A session gates its uncommitted work, so the comparison is never
# against a clean checkout. A file a test must write belongs under its
# scratch or an ignored path.
#
# A snapshot is the tree object of the working tree, written through a copy
# of the index (`git add -A`, then `git write-tree`), so the real index is
# never touched and `git diff` names what moved. One that cannot be taken
# fails the stage, never passes it.
tree_snapshot() {
  local index tree rc
  index=$(mktemp) || return 1
  cp "$(git rev-parse --git-path index)" "$index" 2>/dev/null || rm -f "$index"
  GIT_INDEX_FILE=$index git add -A >/dev/null && tree=$(GIT_INDEX_FILE=$index git write-tree)
  rc=$?
  rm -f "$index"
  ((rc == 0)) && [[ $tree =~ ^[0-9a-f]{40}([0-9a-f]{24})?$ ]] && echo "$tree"
}

tree_stage() {
  local after
  if [[ -z $tree_before ]]; then
    echo "gate: tree: no snapshot of the working tree before the first stage (git add -A or git write-tree failed through a copy of the index): what the stages wrote cannot be told" >&2
    return 1
  fi
  if ! after=$(tree_snapshot); then
    echo "gate: tree: no snapshot of the working tree after the last stage (git add -A or git write-tree failed through a copy of the index)" >&2
    return 1
  fi
  [[ $after == "$tree_before" ]] && return 0
  echo "gate: tree: the working tree changed while the gate ran: a stage wrote these paths (a test regenerating a golden, or writing a file git neither tracks nor ignores), or another hand edited them. Put back what a stage wrote, and move a file a test writes under its scratch or an ignored path:" >&2
  git diff --name-status "$tree_before" "$after" >&2
  return 1
}

run_stage() {
  case $1 in
    tree) tree_stage ;;
    build) cargo build --workspace ;;
    artifacts) artifacts ;;
    features) features ;;
    test) cargo nextest run --workspace --all-targets ;;
    clippy) cargo clippy --workspace --all-targets --all-features -- -D warnings ;;
    winclippy) winclippy ;;
    fmt) cargo fmt --all -- --check ;;
    diff) git diff --check ;;
    docs) tools/docs-check.sh ;;
    arch) tools/arch-check.sh ;;
    trade) tools/trade-check.sh ;;
    bothy) python3 -I tools/bothy.py check ;;
    doc) RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps ;;
    *) echo "gate.sh: no stage named '$1'" >&2; return 2 ;;
  esac
}

# The usage is the header's lines from the fourth to the first bare `#`.
usage() { awk 'NR >= 4 { if ($0 == "#") exit; sub(/^# ?/, ""); print }' "$0"; }

selected=()
case ${1:-} in
  '') selected=("${names[@]}"); selection=full ;;
  --docs) selected=("${DOCS[@]}"); selection=--docs ;;
  --only)
    selection="--only ${2:-}"
    for name in "${names[@]}"; do [[ ${2:-} == "$name" ]] && selected=("$2"); done
    if ((${#selected[@]} == 0)); then
      echo "gate.sh: --only takes one of: ${names[*]}" >&2; exit 2
    fi ;;
  -h | --help) usage; exit 0 ;;
  *) usage >&2; exit 2 ;;
esac

# The record's fields that are the run's, read before any stage: what
# the gate judged is the tree it found.
started=$(date -u +%Y-%m-%dT%H:%M:%SZ)
head=$(git rev-parse --short HEAD 2>/dev/null) || head=none
if porcelain=$(git status --porcelain 2>/dev/null); then
  [[ -z $porcelain ]] && found=clean || found=dirty
else
  found=unknown
fi

tree_before=''
[[ " ${selected[*]} " == *' tree '* ]] && tree_before=$(tree_snapshot)

# The skips (the header): one file for the run, emptied before each stage.
GATE_SKIPS=$(mktemp) || { echo "gate.sh: no file for the stages' skips" >&2; exit 2; }
export GATE_SKIPS
trap 'rm -f "$GATE_SKIPS"' EXIT

rcs=(); secs=(); skips=()
for stage in "${selected[@]}"; do
  printf '\n==> gate: %s\n' "$stage"
  : >"$GATE_SKIPS"
  start=$SECONDS
  run_stage "$stage"
  rc=$?
  rcs+=("$rc"); secs+=($((SECONDS - start)))
  skip=$(<"$GATE_SKIPS")
  skips+=("${skip//$'\n'/; }")
done

failed=0; skipped=''
printf '\n%-9s %3s %7s\n' stage rc seconds
for i in "${!selected[@]}"; do
  printf '%-9s %3d %7d%s\n' "${selected[$i]}" "${rcs[$i]}" "${secs[$i]}" "${skips[$i]:+  skipped: ${skips[$i]}}"
  ((rcs[i] == 0)) || failed=1
  [[ -n ${skips[$i]} ]] && skipped+="${skipped:+, }${selected[$i]}"
done

# The record (the header). Its failure is reported and leaves the exit
# status to the stages.
record() {
  local i
  mkdir -p "$(dirname "$VERDICTS")" 2>/dev/null || return 1
  { for i in "${!selected[@]}"; do
      printf '%s\t%s\t%s\t%s\t%s\t%d\t%d\n' "$started" "$head" "$found" "$selection" "${selected[$i]}" "${rcs[$i]}" "${secs[$i]}"
    done >>"$VERDICTS"; } 2>/dev/null
}
record || echo "gate: verdicts: could not append to $VERDICTS, so this run is not in the record; the verdict below stands" >&2

if ((failed)); then echo 'gate: FAILED'; exit 1; fi
if [[ -n $skipped ]]; then echo "gate: green, with checks skipped in $skipped (the table names them)"; exit 0; fi
echo 'gate: green'
