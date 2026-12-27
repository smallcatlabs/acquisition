#!/usr/bin/env bash
# arch-check-breakers.sh — proves the dependency guard in arch-check.sh
# (§5) and the one-reader rule on a line's group (§7), fail closed, by
# breaking the code and the tool and watching it refuse. The registry's
# cases are in `docs-check-breakers.sh`.
#
# The guard's recurring fault is a reader whose empty, partial or
# renamed answer satisfies every rule. Each case here is one such
# reader, or a route a future crate could take, and states what the
# guard must say about it — a refusal is evidence only when it names
# the property, because a malformed breaker can print a refusal that
# is not the property (a shell quote closed early; BSD grep without
# -P). So an edit that does not apply, or leaves the tool
# unparseable, fails the suite instead of passing as a refusal.
#
# The spawn rule's cases (§9) append to a test file the tree has, so no
# case is also a layout refusal. The exempt-route cases (§11) drift one
# copy of the set, or the daemon's declaration under both, or hide a
# copy's literal from the reader. The timer cases (§12) write a tokio
# timer where the daemon's production runs, before or after a file's tail
# test module, under a test attribute that is no module and through an
# import of the timer module (alone, or in a tokio group) or of the crate
# renamed, and the
# blocking case (§10) a second blocking task. The transport edges (§5,
# C161; check 13 retired onto them) refuse reqwest declared by a
# second member, by the daemon again, through an alias the workspace
# declares and the daemon inherits, or through a non-member crate the
# daemon links, one of them named as the transport crate is; a member but the daemon linking the transport crate; and
# the transport crate linking a member; a member but the daemon linking
# the pacing crate, a runtime in it, and it linking a member the row does
# not name (C1, C15); the table's other rows refuse
# rusqlite declared by a member but the store, SQLite's own crate by a
# member, keyring by a member but
# the daemon, in its tests too, and mimalloc by a library or the daemon; the listener's edges (§5, C207)
# refuse the listener's crate linking a member and the MCP, the daemon or
# the search linking it; any other HTTP client,
# a stand-in under a client's name, declared by a member, reached
# through a non-member crate, or taken by the daemon's tests, and hyper
# or hyper-util named by a member though axum may bring hyper to serve,
# and the reader that walks no member. Check 15's cases build a
# second production transport (in another file, under an alias, in the
# constructor itself) and a second production choke point (in another
# file, in the builder, behind a `#[cfg(test)]` item that is no tail
# module), and name the transport crate outside the choke point's file (a
# seam type imported, an exported item reached, the crate renamed, an
# import wrapped over lines, a `#[cfg(test)]` item that is no tail
# module), and re-export one of its items from the choke point's file to
# production; a comment and a tail test module pass. Check 16's cases move an
# excluded mutant's line, change the code where one stands (a guard
# renamed or lengthened, an operator widened), and list an exclusion the
# check cannot place (a whole function, an escape that is a class, no
# line). Check 18's cases take the allocator's declaration from the CLI
# and from the window, give the MCP server the system's, and declare one
# in the daemon, a second in a program and one in an example; a comment
# that names the attribute passes. Check 19's cases set a mock world's
# variables by hand in a tool, in a skill and in a file named like the
# excepted rung, turn the keyring off with an empty value, evaluate the
# generator's answer unread, take a cleared prefix from
# the definition, and give a tool's program the caller's environment
# whole. The TLS stack's cases (§5, C169)
# give the one client another stack by each way the check reads: a
# feature added to the transport's reqwest line or dropped from it, the
# daemon's dev line alone moved, the native backend or the native roots
# on both lines, another crypto provider, a second rustls, a patched
# rustls at the same version, a TLS option on a client builder, and a
# crypto provider installed in the daemon's source; a comment that names
# one passes.
#
# Run it when an edge is added to arch-check.sh, not in the gate: it
# runs the check once per case. `--part 2/4` runs the second of four
# parts, every fourth case, so CI runs the parts side by side, each in a
# checkout of its own: two in one tree would edit the same files. A part
# with no case in it fails. Every case restores the files it touched from
# copies and compares them byte for byte — never `git checkout`, which
# discards uncommitted work — and a trap
# restores on any exit. Needs python3 and perl beside bash and jq.
set -uo pipefail
cd "$(dirname "$0")/.."

part=1 parts=1
if (($#)); then
  if [[ $# -ne 2 || $1 != --part || ! $2 =~ ^([1-9][0-9]?)/([1-9][0-9]?)$ ]] || ((BASH_REMATCH[1] > BASH_REMATCH[2])); then
    echo "usage: tools/arch-check-breakers.sh [--part <n>/<of>], n from 1 to of" >&2; exit 2
  fi
  part=${BASH_REMATCH[1]} parts=${BASH_REMATCH[2]}
fi

# The paths the cases create and every restore removes, named once: a
# path already there is someone's (uncommitted work, or a link to it),
# and removing it would lose it, so the suite refuses to start.
owned=(crates/acquisition-helper crates/acquisition-client/src/zz_breaker.rs crates/acquisition-cli/src/zz_breaker.rs
       crates/acquisition-mcp/src/zz_breaker.rs crates/acquisition-search/src/zz_breaker.rs crates/acquisition-cli/tests/zz_breaker.rs
       crates/acquisition-daemon/src/zz_breaker.rs crates/acquisition-transport/src/zz_breaker.rs
       crates/acquisition-store/examples/zz_breaker.rs crates/acquisition-daemon/src/daemon/tests/zz_breaker.rs
       crates/acquisition-window/src/zz_breaker.rs crates/acquisition-desktop/src/zz_breaker.rs
       crates/acquisition-search/examples/zz_breaker.rs tools/zz_breaker.py tools/tracer-rung-zz_breaker.sh .claude/skills/mock-session/zz_breaker.md)
for p in "${owned[@]}"; do
  if [[ -e $p || -L $p ]]; then
    echo "refusing to start: $p exists, and the suite would delete it on every restore"; exit 2
  fi
done

scratch=$(mktemp -d "${TMPDIR:-/tmp}/acq-breakers.XXXXXX")
files=(Cargo.toml Cargo.lock crates/acquisition-plan/Cargo.toml crates/acquisition-store/Cargo.toml crates/acquisition-search/Cargo.toml crates/acquisition-cli/Cargo.toml crates/acquisition-mcp/Cargo.toml crates/acquisition-client/Cargo.toml crates/acquisition-daemon/Cargo.toml crates/acquisition-cli/tests/main.rs crates/acquisition-cli/tests/harness/mod.rs crates/acquisition-daemon/tests/main.rs crates/acquisition-daemon/tests/environment.rs tools/arch-check.sh
       crates/acquisition-client/tests/harness/mod.rs crates/acquisition-daemon/src/daemon/routes.rs tools/tracer-verify.py
       crates/acquisition-daemon/src/ratelimit.rs crates/acquisition-daemon/src/auth.rs crates/acquisition-daemon/src/daemon/kinds.rs
       crates/acquisition-transport/Cargo.toml crates/acquisition-daemon/src/ratelimit/choke.rs crates/acquisition-daemon/src/daemon.rs
       .cargo/mutants.toml crates/acquisition-pacing/src/limiter.rs crates/acquisition-pacing/Cargo.toml crates/acquisition-loopback/Cargo.toml
       crates/acquisition-window/Cargo.toml crates/acquisition-desktop/Cargo.toml crates/acquisition-cli/src/main.rs
       crates/acquisition-mcp/src/main.rs crates/acquisition-desktop/src/main.rs tools/mock-world.json tools/window-bar.py tools/tracer-rung.sh)
for f in "${files[@]}"; do mkdir -p "$scratch/keep/$(dirname "$f")"; cp "$f" "$scratch/keep/$f"; done
restore() {
  local f
  for f in "${files[@]}"; do
    cp "$scratch/keep/$f" "$f"
    cmp -s "$scratch/keep/$f" "$f" || { echo "RESTORE FAILED: $f"; exit 2; }
  done
  rm -rf "${owned[@]}"
}
trap 'restore; rm -rf "$scratch"' EXIT

# ---- scratch crates outside the tree -----------------------------------
root=$PWD
crate() {  # crate <dir> <name> <version> <manifest tail>
  mkdir -p "$scratch/x/$1/src"; printf 'pub fn f() {}\n' >"$scratch/x/$1/src/lib.rs"
  printf '[package]\nname = "%s"\nversion = "%s"\nedition = "2024"\n%b' "$2" "$3" "$4" >"$scratch/x/$1/Cargo.toml"
}
crate bridge  external-bridge  0.1.0 "\n[dependencies]\nacquisition-daemon = { path = \"$root/crates/acquisition-daemon\" }\n"
crate dup1    duplicate-helper 0.1.0 ""
crate dup2    duplicate-helper 0.2.0 "\n[dependencies]\nacquisition-protocol = { path = \"$root/crates/acquisition-protocol\" }\n"
crate devonly devonly          0.1.0 ""
crate outside outside          0.1.0 "\n[dev-dependencies]\ndevonly = { path = \"$scratch/x/devonly\" }\n"
crate impostor  acquisition-transport 0.9.0 "\n[dependencies]\nreqwest = { version = \"0.12\", default-features = false, features = [\"json\", \"rustls-tls\"] }\n"
crate httpbridge http-bridge   0.1.0 "\n[dependencies]\nreqwest = { version = \"0.12\", default-features = false, features = [\"json\", \"rustls-tls\"] }\n"
crate fakeureq  ureq          0.1.0 ""
crate fetcher   fetcher       0.1.0 "\n[dependencies]\nureq = { path = \"$scratch/x/fakeureq\" }\n"

# ---- edits ---------------------------------------------------------------
adddep() {  # adddep <manifest> <line> [<table, default [dependencies]>]
  python3 - "$1" "$2" "${3:-[dependencies]}" <<'PY'
import pathlib, sys
p = pathlib.Path(sys.argv[1]); s = p.read_text(); a = sys.argv[3] + '\n'
if s.count(a) == 0: s += '\n' + a
assert s.count(a) == 1, sys.argv[3]
p.write_text(s.replace(a, a + sys.argv[2] + '\n', 1))
PY
}
helper() {  # helper <manifest tail>: a workspace member the planner links
  mkdir -p crates/acquisition-helper/src; printf 'pub fn helper() {}\n' >crates/acquisition-helper/src/lib.rs
  printf '[package]\nname = "acquisition-helper"\nversion.workspace = true\nedition.workspace = true\n\n%b' "$1" >crates/acquisition-helper/Cargo.toml
  python3 - <<'PY'
import pathlib
p = pathlib.Path('Cargo.toml'); s = p.read_text(); a = '    "crates/acquisition-plan",\n'; assert s.count(a) == 1
p.write_text(s.replace(a, a + '    "crates/acquisition-helper",\n', 1))
PY
}
member_links_helper() { helper "$2"; adddep "crates/$1/Cargo.toml" 'acquisition-helper = { path = "../acquisition-helper" }' "${3:-[dependencies]}"; }   # <member> <helper manifest tail> [table]
plan_links_helper() { member_links_helper acquisition-plan "$1" "${2:-[dependencies]}"; }
tool() {  # tool <python replace old> <new>: an exact-once substitution in arch-check.sh
  python3 - "$1" "$2" <<'PY'
import pathlib, sys
p = pathlib.Path('tools/arch-check.sh'); s = p.read_text()
assert s.count(sys.argv[1]) == 1, 'edit anchor not found once: ' + sys.argv[1][:60]
p.write_text(s.replace(sys.argv[1], sys.argv[2]))
PY
}
TABLE_END='\t\(.[0])\t\(.[1])\t\(.[2])")'"'"' "$meta"); then'
shadow_table() { tool "$TABLE_END" "${TABLE_END/\"\$meta\"); then/\"\$meta\" | $1); then}"; }   # a filter on the table reader's answer
META_CMD='if ! cargo metadata --format-version 1 --all-features --offline >"$meta" 2>/dev/null \
   && ! cargo metadata --format-version 1 --all-features >"$meta"; then'
shadow_meta() { tool "$META_CMD" "if ! cat \"$1\" >\"\$meta\"; then"; }   # a file in place of cargo metadata

# ---- the harness -----------------------------------------------------------
pass=0; failed=0; cases=0
# The refusal's first line, cut to 90 characters, never inside one: `cut -c`
# cuts bytes under the C locale, and half an em dash makes the saved output
# binary to grep.
clip() { python3 -Ic 'import sys; print(sys.stdin.readline().rstrip("\n")[:90])'; }
run_case() {  # run_case <name> <refuse|pass> <pattern the output must contain> <setup...>
  local name=$1 want=$2 pattern=$3; shift 3
  local out status verdict
  ((cases++ % parts == part - 1)) || return 0
  if ! "$@" 2>"$scratch/setup.err"; then
    printf 'FAIL    %-52s the breaker did not apply: %s\n' "$name" "$(head -c 200 "$scratch/setup.err")"; failed=$((failed+1)); restore; return
  fi
  if ! bash -n tools/arch-check.sh 2>/dev/null; then
    printf 'FAIL    %-52s the breaker left the tool unparseable\n' "$name"; failed=$((failed+1)); restore; return
  fi
  out=$(tools/arch-check.sh 2>&1); status=$?
  if [[ $want == refuse && $status -ne 0 && $out == *"$pattern"* ]] \
     || [[ $want == pass && $status -eq 0 && $out == *"$pattern"* ]]; then
    printf 'ok      %-52s %s: %s\n' "$name" "$want" "$(grep -m1 -F "$pattern" <<<"$out" | clip)"; pass=$((pass+1))
  else
    printf 'FAIL    %-52s wanted %s with "%s"; exit %d, got:\n%s\n' "$name" "$want" "$pattern" "$status" "$(grep -E 'EDGE|GROUP|LAYOUT|EXEMPT|TIMER|BLOCKING|TRANSPORT|MUTANT|dependencies|layout|exempt|timers|blocking|transport|excluded mutants' <<<"$out" | sed 's/^/          /')"
    failed=$((failed+1))
  fi
  restore
}
none() { :; }
P='acquisition-plan → acquisition-helper → acquisition-daemon'
TR='links acquisition-daemon reqwest tokio transitively'   # the daemon brings the two the planner refuses with it

echo '== the code: edges the planner must not have'
run_case 'clean tree'                                            pass   'ok      dependencies' none
run_case 'plan links core directly'                              refuse 'links acquisition-daemon —' adddep crates/acquisition-plan/Cargo.toml 'acquisition-daemon = { path = "../acquisition-daemon" }'
run_case 'plan links an async runtime'                           refuse 'acquisition-plan       links tokio —' adddep crates/acquisition-plan/Cargo.toml 'tokio = { workspace = true }'
run_case 'plan → helper → core'                                  refuse "$P" plan_links_helper '[dependencies]\nacquisition-daemon = { path = "../acquisition-daemon" }\n'
run_case "helper → core under cfg(windows)"                      refuse "$P" plan_links_helper "[target.'cfg(windows)'.dependencies]\nacquisition-daemon = { path = \"../acquisition-daemon\" }\n"
run_case 'helper → core optional behind a feature'               refuse "$P" plan_links_helper '[dependencies]\nacquisition-daemon = { path = "../acquisition-daemon", optional = true }\n\n[features]\ndaemon = ["dep:acquisition-daemon"]\n'
run_case 'helper → external-bridge (optional, no member) → core' refuse 'acquisition-helper → external-bridge → acquisition-daemon' plan_links_helper "[dependencies]\nexternal-bridge = { path = \"$scratch/x/bridge\", optional = true }\n"
run_case 'union over targets: cfg(unix) then cfg(windows)'       refuse "$P" plan_links_helper "[target.'cfg(windows)'.dependencies]\nacquisition-daemon = { path = \"../acquisition-daemon\" }\n" "[target.'cfg(unix)'.dependencies]"

echo '== the code: the edges of the split'"'"'s step 3 (C1 as amended; §2.1)'
DP='acquisition-daemon = { path = "../acquisition-daemon" }'
CP='acquisition-client = { path = "../acquisition-client" }'
run_case 'client links daemon directly'                          refuse 'acquisition-client     links acquisition-daemon —' adddep crates/acquisition-client/Cargo.toml "$DP"
run_case 'client links plan directly'                            refuse 'acquisition-client     links acquisition-plan —' adddep crates/acquisition-client/Cargo.toml 'acquisition-plan = { path = "../acquisition-plan" }'
run_case 'client → helper → daemon'                              refuse 'acquisition-client → acquisition-helper → acquisition-daemon' member_links_helper acquisition-client "[dependencies]\n$DP\n"
run_case 'daemon links client directly'                          refuse 'acquisition-daemon     links acquisition-client —' adddep crates/acquisition-daemon/Cargo.toml "$CP"
run_case 'daemon links client as a dev-dependency'               refuse 'acquisition-daemon     links acquisition-client —' adddep crates/acquisition-daemon/Cargo.toml "$CP" '[dev-dependencies]'
run_case 'daemon links plan directly'                            refuse 'acquisition-daemon     links acquisition-plan —' adddep crates/acquisition-daemon/Cargo.toml 'acquisition-plan = { path = "../acquisition-plan" }'
run_case 'daemon → helper → client'                              refuse 'acquisition-daemon → acquisition-helper → acquisition-client' member_links_helper acquisition-daemon "[dependencies]\n$CP\n"
run_case 'the CLI links the daemon directly'                     refuse 'is linked by acquisition-cli' adddep crates/acquisition-cli/Cargo.toml "$DP"
run_case 'the MCP links the daemon directly'                     refuse 'is linked by acquisition-mcp' adddep crates/acquisition-mcp/Cargo.toml "$DP"
run_case 'the CLI → helper → daemon'                             refuse 'acquisition-cli → acquisition-helper → acquisition-daemon' member_links_helper acquisition-cli "[dependencies]\n$DP\n"
run_case 'the CLI → helper → daemon under cfg(windows)'          refuse 'acquisition-cli → acquisition-helper → acquisition-daemon' member_links_helper acquisition-cli "[target.'cfg(windows)'.dependencies]\n$DP\n"
run_case 'plan links client directly'                            refuse 'acquisition-plan       links acquisition-client —' adddep crates/acquisition-plan/Cargo.toml "$CP"
# store → daemon and store → client are cycles (the daemon and the
# client link the store), and Cargo refuses a cycle
# before any guard reads the graph: the refusal is Cargo's, named as
# such — the edge is unreachable by construction, not by the rule.
run_case 'store links client directly (a cycle: Cargo refuses it first)' refuse 'cargo metadata failed' adddep crates/acquisition-store/Cargo.toml "$CP"
run_case 'store links daemon directly (a cycle: Cargo refuses it first)' refuse 'cargo metadata failed' adddep crates/acquisition-store/Cargo.toml "$DP"
echo '== the code: the one HTTP client'"'"'s crate (C161, C1 as amended, #160)'
REQWEST_DEP='reqwest = { version = "0.12", default-features = false, features = ["json", "rustls-tls"] }'
TP='acquisition-transport = { path = "../acquisition-transport" }'
inherited() { adddep Cargo.toml 'web = { package = "reqwest", version = "0.12", default-features = false, features = ["json", "rustls-tls"] }' '[workspace.dependencies]' && adddep crates/acquisition-daemon/Cargo.toml 'web = { workspace = true }'; }
# The alias beside the dev-dependency's own name is Cargo's refusal (one
# package, two names); with the dev name aliased alike it passes Cargo,
# and the rule must refuse it.
inherited_alike() {
  inherited && python3 - <<'PY'
import pathlib
p = pathlib.Path('crates/acquisition-daemon/Cargo.toml'); s = p.read_text(); a = 'reqwest = { version = "0.12",'
assert s.count(a) == 1, 'the dev-dependency line not found once'
p.write_text(s.replace(a, 'web = { package = "reqwest", version = "0.12",'))
PY
}
run_case 'the transport edges as they stand'                     pass   'reqwest only through transport' none
run_case 'a second member declares reqwest'                      refuse 'reqwest                is linked by acquisition-client (normal, ' adddep crates/acquisition-client/Cargo.toml "$REQWEST_DEP"
run_case 'the daemon declares reqwest again'                     refuse 'reqwest                is linked by acquisition-daemon (normal, ' adddep crates/acquisition-daemon/Cargo.toml "$REQWEST_DEP"
run_case 'a workspace reqwest alias beside the dev name (Cargo refuses it first)' refuse 'cargo metadata failed' inherited
run_case 'a workspace reqwest alias, the dev name aliased alike' refuse 'reqwest                is linked by acquisition-daemon (normal, ' inherited_alike
run_case 'the daemon links a non-member crate that links reqwest' refuse 'reqwest                is linked by http-bridge (normal, ' adddep crates/acquisition-daemon/Cargo.toml "http-bridge = { path = \"$scratch/x/httpbridge\" }"
run_case 'the daemon links a non-member named acquisition-transport' refuse 'reqwest                is linked by acquisition-transport (normal, path+file://' adddep crates/acquisition-daemon/Cargo.toml "transport_bridge = { package = \"acquisition-transport\", path = \"$scratch/x/impostor\" }"
# The table's other rows (C48, invariant 5): rusqlite's normal edge is the
# store's alone, any member's tests may link it; keyring is the daemon's
# alone, its tests' included.
run_case 'a second member declares rusqlite'                     refuse 'rusqlite               is linked by acquisition-plan (normal, ' adddep crates/acquisition-plan/Cargo.toml 'rusqlite = "0.43"'
run_case 'a member declares SQLite'"'"'s own crate'                   refuse 'libsqlite3-sys         is linked by acquisition-plan (normal, ' adddep crates/acquisition-plan/Cargo.toml 'libsqlite3-sys = "0.40"'
run_case 'a second member declares keyring'                      refuse 'keyring                is linked by acquisition-cli (normal, ' adddep crates/acquisition-cli/Cargo.toml 'keyring = "3"'
run_case 'a member'"'"'s tests declare keyring'                      refuse 'keyring                is linked by acquisition-cli (dev, ' adddep crates/acquisition-cli/Cargo.toml 'keyring = "3"' '[dev-dependencies]'
# mimalloc (C213) is the three programs' that hold a corpus, never a
# library's or the daemon's; check 18's cases take an edge away.
run_case 'a library declares mimalloc'                           refuse 'mimalloc               is linked by acquisition-search (normal, ' adddep crates/acquisition-search/Cargo.toml 'mimalloc.workspace = true'
run_case 'the daemon declares mimalloc'                          refuse 'mimalloc               is linked by acquisition-daemon (normal, ' adddep crates/acquisition-daemon/Cargo.toml 'mimalloc.workspace = true'
run_case 'a frontend links the transport crate'                  refuse 'acquisition-transport  is linked by acquisition-cli' adddep crates/acquisition-cli/Cargo.toml "$TP"
run_case 'the client links the transport crate'                  refuse 'acquisition-transport  is linked by acquisition-cli acquisition-client' adddep crates/acquisition-client/Cargo.toml "$TP"
run_case 'the transport crate links a member'                    refuse 'acquisition-transport  links acquisition-protocol' adddep crates/acquisition-transport/Cargo.toml 'acquisition-protocol = { path = "../acquisition-protocol" }'
# The pacing crate (C1, C15): the daemon's alone, and no runtime in it.
run_case 'the client links the pacing crate'                     refuse 'acquisition-pacing     is linked by acquisition-cli acquisition-client' adddep crates/acquisition-client/Cargo.toml 'acquisition-pacing = { path = "../acquisition-pacing" }'
run_case 'the pacing crate links a runtime'                      refuse 'acquisition-pacing     links tokio —' adddep crates/acquisition-pacing/Cargo.toml 'tokio.workspace = true'
run_case 'the pacing crate links another member'                 refuse 'acquisition-pacing     links acquisition-helper' member_links_helper acquisition-pacing ''
# Any HTTP client, not reqwest alone: a client crate is named by a
# local stand-in under its name, so the cases need no registry; hyper is
# the real one, which axum already brings the desktop program.
UQ="ureq = { path = \"$scratch/x/fakeureq\" }"
run_case 'the desktop serves its page over hyper, through axum'  pass   'no HTTP client but through transport' none
run_case 'the client declares another HTTP client'              refuse 'acquisition-client     reaches ureq outside the transport crate' adddep crates/acquisition-client/Cargo.toml "$UQ"
run_case 'the CLI links a crate that links another client'      refuse 'acquisition-cli → fetcher → ureq' adddep crates/acquisition-cli/Cargo.toml "fetcher = { path = \"$scratch/x/fetcher\" }"
run_case 'the daemon declares another client beside the transport' refuse 'acquisition-daemon     reaches ureq outside the transport crate' adddep crates/acquisition-daemon/Cargo.toml "$UQ"
run_case 'the daemon'"'"'s tests take another client'             refuse 'acquisition-daemon     reaches ureq outside the transport crate' adddep crates/acquisition-daemon/Cargo.toml "$UQ" '[dev-dependencies]'
run_case 'the CLI names hyper itself'                            refuse 'acquisition-cli        reaches hyper outside the transport crate' adddep crates/acquisition-cli/Cargo.toml 'hyper = "1"'
run_case 'the HTTP client reader walks no member'               refuse 'the HTTP client reader walked 0 members' tool '| "read\t\($name[$m])",' '| empty,'
run_case 'the store names hyper-util itself'                     refuse 'acquisition-store      reaches hyper-util outside the transport crate' adddep crates/acquisition-store/Cargo.toml 'hyper-util = "0.1"'
echo '== the code: the loopback listener'"'"'s crate (C207, C1)'
LP='acquisition-loopback = { path = "../acquisition-loopback" }'
run_case 'the listener crate links a member'                     refuse 'acquisition-loopback   links acquisition-protocol' adddep crates/acquisition-loopback/Cargo.toml 'acquisition-protocol = { path = "../acquisition-protocol" }'
run_case 'the MCP links the listener crate'                      refuse 'acquisition-loopback   is linked by acquisition-mcp' adddep crates/acquisition-mcp/Cargo.toml "$LP"
run_case 'the daemon links the listener crate'                   refuse 'acquisition-daemon     links acquisition-loopback —' adddep crates/acquisition-daemon/Cargo.toml "$LP"
run_case 'the search links the listener crate'                   refuse 'acquisition-search     links acquisition-loopback —' adddep crates/acquisition-search/Cargo.toml "$LP"
run_case 'the desktop program links the daemon'                  refuse 'acquisition-daemon     is linked by acquisition-desktop' adddep crates/acquisition-desktop/Cargo.toml 'acquisition-daemon = { path = "../acquisition-daemon" }'
echo '== the code: the crate of a window'"'"'s rules (C208)'
WM=crates/acquisition-window/Cargo.toml
run_case 'the window'"'"'s rules as they stand'                      pass   'nothing ∌ window' none
run_case 'the window'"'"'s rules link a runtime'                     refuse 'acquisition-window     links tokio —' adddep $WM 'tokio.workspace = true'
run_case 'the window'"'"'s rules link the listener crate'            refuse 'acquisition-window     links acquisition-loopback —' adddep $WM "$LP"
run_case 'the window'"'"'s rules link the verbs crate'               refuse 'acquisition-window     links acquisition-verbs —' adddep $WM 'acquisition-verbs = { path = "../acquisition-verbs" }'
run_case 'the window'"'"'s rules link the client in their tests'     refuse 'acquisition-window     links acquisition-client —' adddep $WM "$CP" '[dev-dependencies]'
run_case 'the MCP links the window'"'"'s rules'                      refuse 'acquisition-window     is linked by acquisition-mcp' adddep crates/acquisition-mcp/Cargo.toml 'acquisition-window = { path = "../acquisition-window" }'
window_src() { printf '// breaker\nfn f() { let _ = %s; }\n' "$1" >crates/acquisition-window/src/zz_breaker.rs; }   # <expression>
run_case 'the window'"'"'s rules open a facts file'                  refuse 'opens a door only the verbs crate opens' window_src 'acquisition_store::Store::open_read_only(path)'
run_case 'the window'"'"'s rules read the clock'                     refuse 'crates/acquisition-window/src    reads a clock' window_src 'acquisition_store::now()'
window_note() { printf '%b' "$1" >crates/acquisition-window/src/zz_breaker.rs; }   # <text>
run_case 'a comment in the window'"'"'s rules names the clock'       pass   'nothing ∌ window' window_note '// acquisition_store::now is the program'"'"'s to read (C208)\n'
# C169: the stack the Rust daemon has presented. Each refusal is matched
# on the line of the graph that differs, never on the verdict alone, so a
# case green for another line's reason fails here.
reqwest_features() {  # reqwest_features <features list> <manifest>...: in place of each manifest's reqwest features
  local list=$1 m; shift
  for m in "$@"; do
    python3 - "$list" "$m" <<'PY' || return 1
import pathlib, sys
p = pathlib.Path(sys.argv[2]); s = p.read_text(); a = 'default-features = false, features = ["json", "rustls-tls"]'
assert s.count(a) == 1, 'the reqwest line not found once in ' + sys.argv[2]
p.write_text(s.replace(a, 'default-features = false, features = ' + sys.argv[1]))
PY
  done
}
TM=crates/acquisition-transport/Cargo.toml
DM=crates/acquisition-daemon/Cargo.toml
# A copy of the rustls the graph resolves, patched in under the registry's
# name: the same version from another source.
patched_rustls() {
  local dir
  dir=$(cargo metadata --format-version 1 --all-features | jq -r '[.packages[] | select(.name == "rustls" and (.version | startswith("0.23."))) | .manifest_path][0]') || return 1
  [[ -f $dir ]] || { echo 'no rustls 0.23 manifest in the graph' >&2; return 1; }
  cp -R "$(dirname "$dir")" "$scratch/x/rustls-fork" && adddep Cargo.toml "rustls = { path = \"$scratch/x/rustls-fork\" }" '[patch.crates-io]'
}
words() { printf '%b' "$2" >"$1"; }   # words <file> <text>: a source file no module names, read by the grep alone
G='graph:  '
SET='the TLS stack          is set in source'
run_case 'the TLS stack as it stands'                            pass   'the TLS stack as named' none
run_case 'the one client offers HTTP/2'                          refuse "${G}declared acquisition-transport normal ^0.12 no-default-features http2,json,rustls-tls" reqwest_features '["json", "rustls-tls", "http2"]' $TM
run_case 'the one client drops its TLS feature (the dev line would put it back)' refuse "${G}declared acquisition-transport normal ^0.12 no-default-features json"$'\n' reqwest_features '["json"]' $TM
run_case 'the daemon'"'"'s test client alone declares another line' refuse "${G}declared acquisition-daemon dev ^0.12 no-default-features http2,json,rustls-tls" reqwest_features '["json", "rustls-tls", "http2"]' $DM
run_case 'both lines take the native TLS backend'                refuse "${G}declared acquisition-transport normal ^0.12 no-default-features json,native-tls" reqwest_features '["json", "native-tls"]' $TM $DM
run_case 'both lines take the platform'"'"'s roots'              refuse "${G}resolved reqwest 0.12 crates.io json,rustls-tls-native-roots" reqwest_features '["json", "rustls-tls-native-roots"]' $TM $DM
run_case 'rustls gains the aws-lc-rs provider'                   refuse "${G}resolved rustls 0.23 crates.io aws" adddep $TM 'rustls = { version = "0.23", features = ["aws-lc-rs"] }'
run_case 'a second rustls joins the graph'                       refuse "${G}resolved rustls 0.22 crates.io" adddep $TM 'rustls_old = { package = "rustls", version = "0.22", default-features = false }'
run_case 'rustls patched from a path at the same version'        refuse "${G}resolved rustls 0.23 path" patched_rustls
run_case 'a client builder sets a TLS option'                    refuse "$SET" words crates/acquisition-transport/src/zz_breaker.rs 'fn f() {\n    let _ = reqwest::Client::builder().min_tls_version(reqwest::tls::Version::TLS_1_3);\n}\n'
run_case 'the daemon installs a crypto provider'                 refuse "$SET" words crates/acquisition-daemon/src/zz_breaker.rs 'fn f() {\n    let _ = rustls::crypto::ring::default_provider().install_default();\n}\n'
run_case 'a comment names a TLS option'                          pass   'the TLS stack as named' words crates/acquisition-daemon/src/zz_breaker.rs '// install_default is never called here (C169)\n'
run_case 'the store links tokio through a [dependencies.tokio] table' refuse 'acquisition-store      links tokio' adddep crates/acquisition-store/Cargo.toml 'workspace = true' '[dependencies.tokio]'

echo '== the code: one production transport, built by one choke point (check 15, #216)'
PT='a second one is an HTTP client no gate counts'
PC='a second choke point is a second gate'
CHOKE_RS=crates/acquisition-daemon/src/ratelimit/choke.rs
DAEMON_RS=crates/acquisition-daemon/src/daemon.rs
inside() {  # inside <file> <anchor> <line>: the line added after the anchor, found once
  python3 - "$1" "$2" "$3" <<'PY'
import pathlib, sys
p = pathlib.Path(sys.argv[1]); s = p.read_text(); a = sys.argv[2]
assert s.count(a) == 1, 'anchor not found once: ' + a[:60]
p.write_text(s.replace(a, a + sys.argv[3], 1))
PY
}
LET='        let production = acquisition_transport::Production::new(crate::provider::USER_AGENT);\n'
BUILD='        let choke = ChokePoint::with_clock_and_rails(clock, rails, ladder, &self.provider);\n'
run_case 'the one transport, the one choke point'                pass   'the production transport is named once' none
run_case 'a second transport built in the daemon'                refuse "zz_breaker.rs:2 names the production transport outside the choke point's constructor: $PT" words crates/acquisition-daemon/src/zz_breaker.rs '// breaker\nfn f() { let _ = acquisition_transport::Production::new("x"); }\n'
run_case 'the transport imported under another name'             refuse "zz_breaker.rs:1 names the production transport outside" words crates/acquisition-daemon/src/zz_breaker.rs 'use acquisition_transport::Production as Client;\nfn f() { let _ = Client::new("x"); }\n'
run_case 'a second transport in the constructor itself'          refuse 'names the production transport 2 times in ChokePoint::with_clock_and_rails' inside $CHOKE_RS "$(printf "$LET")"$'\n' '        let _second = acquisition_transport::Production::new(crate::provider::USER_AGENT);'$'\n'
PF="names the transport crate outside the choke point's file"
ZZ=crates/acquisition-daemon/src/zz_breaker.rs
run_case 'a seam type imported outside the choke point'          refuse "zz_breaker.rs:1 $PF" words $ZZ 'use acquisition_transport::Transport;\n'
run_case 'an exported client reached outside the choke point'    refuse "zz_breaker.rs:2 $PF" words $ZZ '// breaker\nfn f() { let _ = acquisition_transport::Wire::builder(); }\n'
run_case 'the transport crate under another name'                refuse "zz_breaker.rs:1 $PF" words $ZZ 'use acquisition_transport as seam;\nfn f() { let _ = seam::fetch("x"); }\n'
run_case 'the transport crate in a wrapped import'               refuse "zz_breaker.rs:2 $PF" words $ZZ 'pub(crate) use\n    acquisition_transport::{\n        Answer,\n    };\n'
run_case 'the transport crate behind a cfg(test) item, not a tail module' refuse "zz_breaker.rs:2 $PF" words $ZZ '#[cfg(test)]\nuse acquisition_transport::Transport;\n'
run_case 'the transport crate in a tail test module'             pass   'names the transport crate in crates/acquisition-daemon/src/ratelimit/choke.rs alone' words $ZZ '// breaker\n#[cfg(test)]\nmod tests {\n    use acquisition_transport::Transport;\n}\n'
# The re-export lands on the line after the import, wherever that stands.
SEAM_USE=$(grep -n '^use acquisition_transport::{Answer, Prepared, Transport};$' $CHOKE_RS | cut -d: -f1)
run_case 'the choke point re-exports a seam type to production'  refuse "choke.rs:$((SEAM_USE + 1)) re-exports the transport crate's items to the daemon's production source" inside $CHOKE_RS 'use acquisition_transport::{Answer, Prepared, Transport};'$'\n' 'pub(crate) use acquisition_transport::Answer as Reply;'$'\n'
run_case 'a comment names the transport'                         pass   'the production transport is named once' words crates/acquisition-daemon/src/zz_breaker.rs '// acquisition_transport::Production::new is the choke point'"'"'s alone\n'
run_case 'a second production choke point in the daemon'         refuse "zz_breaker.rs:2 builds a production choke point outside the daemon's builder: $PC" words crates/acquisition-daemon/src/zz_breaker.rs '// breaker\nfn f(c: std::sync::Arc<dyn crate::ratelimit::Clock>, r: std::sync::Arc<crate::rails::Rails>) { let _ = crate::ratelimit::ChokePoint::with_clock_and_rails(c, r, "x"); }\n'
run_case 'the builder builds a second choke point'               refuse 'builds the production choke point 2 times in Builder::build' inside $DAEMON_RS "$(printf "$BUILD")"$'\n' '        let _second = ChokePoint::with_clock_and_rails(Arc::new(crate::ratelimit::SystemClock), Arc::new(Rails::disabled()), "x");'$'\n'
run_case 'a choke point built in a tail test module'             pass   'the production transport is named once' words crates/acquisition-daemon/src/zz_breaker.rs '// breaker\n#[cfg(test)]\nmod tests {\n    fn f(c: std::sync::Arc<dyn crate::ratelimit::Clock>, r: std::sync::Arc<crate::rails::Rails>) { let _ = crate::ratelimit::ChokePoint::with_clock_and_rails(c, r, "x"); }\n}\n'
run_case 'a choke point built behind a cfg(test) item, not a tail module' refuse "builds a production choke point outside the daemon's builder" words crates/acquisition-daemon/src/zz_breaker.rs '// breaker\n#[cfg(test)]\nfn f(c: std::sync::Arc<dyn crate::ratelimit::Clock>, r: std::sync::Arc<crate::rails::Rails>) { let _ = crate::ratelimit::ChokePoint::with_clock_and_rails(c, r, "x"); }\nfn g() {}\n'

echo '== the code: the search crate'"'"'s edges (C89)'
SP='acquisition-search = { path = "../acquisition-search" }'
# The search links the store and the planner, the edges C89 allows, and
# both are in the tree as it stands (the planner for the price a query
# reads, C81): the clean tree is the case, an edit adding either again
# only a manifest Cargo refuses.
run_case 'search links store and plan: what C89 allows'          pass   'ok      dependencies' none
run_case 'search links daemon directly'                          refuse 'acquisition-search     links acquisition-daemon —' adddep crates/acquisition-search/Cargo.toml "$DP"
run_case 'search links client directly'                          refuse 'acquisition-search     links acquisition-client —' adddep crates/acquisition-search/Cargo.toml "$CP"
run_case 'search links an async runtime'                         refuse 'acquisition-search     links tokio' adddep crates/acquisition-search/Cargo.toml 'tokio.workspace = true'
run_case 'search → helper → daemon'                              refuse 'acquisition-search → acquisition-helper → acquisition-daemon' member_links_helper acquisition-search "[dependencies]\n$DP\n"
run_case 'daemon links search directly'                          refuse 'acquisition-daemon     links acquisition-search —' adddep crates/acquisition-daemon/Cargo.toml "$SP"
run_case 'daemon → helper → search'                              refuse 'acquisition-daemon → acquisition-helper → acquisition-search' member_links_helper acquisition-daemon "[dependencies]\n$SP\n"
# The search links the planner, so this edge is a cycle and the refusal
# is Cargo's, as for the store below.
run_case 'plan links search directly (a cycle: Cargo refuses it first)' refuse 'cargo metadata failed' adddep crates/acquisition-plan/Cargo.toml "$SP"
# The search links the store, so this edge is a cycle and the refusal is
# Cargo's, as for the store's other upward edges above.
run_case 'store links search directly (a cycle: Cargo refuses it first)' refuse 'cargo metadata failed' adddep crates/acquisition-store/Cargo.toml "$SP"
intent_in_client() { printf '// breaker: a client that reads intent\npub fn f() -> Option<u32> { let annotations_path = 1; Some(annotations_path) }\n' >crates/acquisition-client/src/zz_breaker.rs; }
run_case 'the intent API named in client/src'                    refuse 'names the intent API' intent_in_client

echo '== the code: a frontend opens a door only the verbs crate opens (C46)'
DR='opens a door only the verbs crate opens'
driver_policy() { printf '"$ACQ" --account "$ACCOUNT" policy clear --if-revision 1\n' >>tools/tracer-rung.sh; }
run_case 'the live-run driver clears a sync policy'              refuse 'the live-run driver names a sync policy' driver_policy
door_in() { printf '// breaker: a frontend opening a door itself\nfn f() { let _ = %s; }\n' "$2" >"crates/$1/src/zz_breaker.rs"; }   # <frontend> <expression>
door_use() { printf '// breaker: a frontend importing a door\nuse %s;\n' "$2" >"crates/$1/src/zz_breaker.rs"; }   # <frontend> <import>
run_case 'the CLI loads the account index'                       refuse "$DR" door_in acquisition-cli 'Index::load(dir)'
run_case 'the MCP opens a facts file'                            refuse "$DR" door_in acquisition-mcp 'Store::open(path)'
run_case 'the CLI opens the facts'"'"' writer'                       refuse "$DR" door_in acquisition-cli 'FactsWriter::open(path)'
run_case 'the MCP records through a writer it was handed'        refuse "$DR" door_in acquisition-mcp '|w: &mut acquisition_store::FactsWriter| w.rebuild()'
run_case 'the CLI opens an intent file'                          refuse "$DR" door_in acquisition-cli 'Annotations::open_for(dir, uuid)'
run_case 'the CLI opens an intent file read-only'                refuse "$DR" door_in acquisition-cli 'Annotations::open_read_only_for(dir, uuid)'
run_case 'the MCP opens an intent file read-only by its path'    refuse "$DR" door_in acquisition-mcp 'Annotations::open_read_only_at(path)'
run_case 'the CLI opens the user file read-only'                 refuse "$DR" door_in acquisition-cli 'User::open_read_only_for(dir)'
run_case 'the MCP compiles a plan'                               refuse "$DR" door_in acquisition-mcp 'plan_refresh(provider, snapshot, now)'
run_case 'the CLI compiles a request'"'"'s plan'                    refuse "$DR" door_in acquisition-cli 'plan_request(provider, snapshot, request, now)'
run_case 'the CLI imports the request'"'"'s compile by another name'  refuse "$DR" door_use acquisition-cli 'acquisition_plan::plan_request as compile'
run_case 'the CLI names the layer'"'"'s own door for a request'     pass   'ok      dependencies'       door_in acquisition-cli 'opened.plan_requested(asked)'
run_case 'the MCP compiles a request'"'"'s next round'              refuse "$DR" door_in acquisition-mcp 'plan_request_after(provider, snapshot, request, sent, now)'
run_case 'the CLI reads a plan'"'"'s JSON itself'                    refuse "$DR" door_in acquisition-cli 'acquisition_plan::RefreshPlan::from_value(&value)'
run_case 'the CLI runs the spend gate'                           refuse "$DR" door_in acquisition-cli 'plan.check_spendable(provider, uuid, intent)'
run_case 'the MCP builds an apply'"'"'s parameters'                refuse "$DR" door_in acquisition-mcp 'apply_params_of(actions, None)'
run_case 'the CLI asks for a quote'                              refuse "$DR" door_in acquisition-cli 'client.quote(jobs, None)'
run_case 'the MCP reads the ledger'                              refuse "$DR" door_in acquisition-mcp 'Persisted::observe(provider)'
run_case 'the CLI opens the use door'                            refuse "$DR" door_in acquisition-cli 'Client::connect(options)'
run_case 'the desktop program opens a facts file read-only'      refuse "$DR" door_in acquisition-desktop 'Store::open_read_only(path)'
run_case 'the desktop program opens an intent file read-only'    refuse "$DR" door_in acquisition-desktop 'Annotations::open_read_only_for(dir, uuid)'

echo '== the code: a frontend serves a page only through the listener'"'"'s crate (C207, #404)'
SV='binds or serves a listener of its own'
run_case 'the desktop program binds a socket of its own'         refuse "$SV" door_in acquisition-desktop 'tokio::net::TcpListener::bind(at)'
run_case 'the CLI serves its routes with axum itself'            refuse "$SV" door_in acquisition-cli 'axum::serve(socket, app)'
run_case 'the MCP binds a socket of the standard library'        refuse "$SV" door_in acquisition-mcp 'std::net::TcpListener::bind(at)'
run_case 'the window'"'"'s rules bind a socket'                       refuse "$SV" window_src 'TcpListener::bind(at)'
listen_note() { printf '// the listener'"'"'s crate binds the TcpListener a page is served on (C207)\n' >crates/acquisition-desktop/src/zz_breaker.rs; }
run_case 'a comment in the desktop program names a listener'     pass   'frontends ∌ a listener of their own' listen_note

echo '== the code: a group'"'"'s meaning has one reader (check 7)'
GR="a group's tree is named outside"
tree_in_cli()    { printf '// breaker: a frontend reading a selector off the syntax\nfn f(m: &Member) -> bool { matches!(m, Member::Is(_)) }\n' >crates/acquisition-cli/src/zz_breaker.rs; }
bound_in_search() { printf '// breaker: a second reader of the bound form\nfn f(m: &BMember) -> bool { matches!(m, BMember::Const(true)) }\n' >crates/acquisition-search/src/zz_breaker.rs; }
qualified()      { printf '// breaker: the same, by its path\nfn f(m: &crate::tree::Member) -> bool { matches!(m, crate::tree::Member::Const(_)) }\n' >crates/acquisition-search/src/zz_breaker.rs; }
run_case 'a frontend matches on a group'"'"'s tree'                 refuse "$GR" tree_in_cli
run_case 'a search module matches on the bound form'             refuse "$GR" bound_in_search
aliased()        { printf '// breaker: the tree under another name\nuse acquisition_search::Member as M;\nfn f(m: &M) -> bool { matches!(m, M::Is(_)) }\n' >crates/acquisition-cli/src/zz_breaker.rs; }
run_case 'the tree under an alias'                               refuse "$GR" aliased
run_case 'the tree named by its path'                            refuse "$GR" qualified
no_group_module() { tool "/src/((tree|parse|print|json|template|group)\\.rs:|" "/src/((tree|parse|print|json|template)\\.rs:|"; }
run_case 'the rule forgets the module that computes the meaning' refuse "$GR" no_group_module

echo '== the code: one test binary of modules per crate, the files that set the environment their own (C122)'
second_plain() { printf '// breaker: a second binary that sets nothing\n#[test]\nfn f() {}\n' >crates/acquisition-cli/tests/zz_breaker.rs; }
merged_session() { printf 'mod watch_recovery;\n' >>crates/acquisition-cli/tests/main.rs; }
run_case 'a second file without session( under tests/'           refuse 'LAYOUT  crates/acquisition-cli/tests: 2 files set no process environment' second_plain
run_case 'a session( file listed as a mod of the plain one'      refuse 'lists watch_recovery as a module' merged_session
merged_setter() { printf 'mod environment;\n' >>crates/acquisition-daemon/tests/main.rs; }
run_case 'a set_var( file listed as a mod of the plain one'      refuse 'lists environment as a module, and environment.rs sets the process environment' merged_setter
setter_unset() { python3 - <<'PY'
import pathlib
p = pathlib.Path('crates/acquisition-daemon/tests/environment.rs'); s = p.read_text()
assert 'set_var(' in s and 'remove_var(' in s, 'the knobs test sets nothing'
p.write_text(s.replace('set_var(', 'set_var_(').replace('remove_var(', 'remove_var_('))
PY
}
run_case 'the daemon'"'"'s knobs test stops setting the environment' refuse 'LAYOUT  crates/acquisition-daemon/tests: 2 files set no process environment' setter_unset
unlisted_root() {  # the CLI manifest's watch_recovery entry deleted
  python3 - <<'PY'
import pathlib
p = pathlib.Path('crates/acquisition-cli/Cargo.toml'); s = p.read_text()
a = '\n[[test]]\nname = "watch_recovery"\npath = "tests/watch_recovery.rs"\n'
assert s.count(a) == 1, 'the watch_recovery entry is not there once'
p.write_text(s.replace(a, ''))
PY
}
discovery_on() {  # the search manifest's autotests = false deleted
  python3 - <<'PY'
import pathlib
p = pathlib.Path('crates/acquisition-search/Cargo.toml'); s = p.read_text()
a = 'autotests = false\n'
assert s.count(a) == 1, 'autotests = false is not there once'
p.write_text(s.replace(a, ''))
PY
}
run_case 'a binary'"'"'s [[test]] entry deleted'                    refuse 'tests/watch_recovery.rs is a test binary'"'"'s root' unlisted_root
run_case 'discovery on beside a binary of modules'               refuse 'acquisition-search/Cargo.toml leaves test discovery on' discovery_on
second_entry() { printf '\n[[test]]\nname = "main_copy"\npath = "tests/main.rs"\n' >>crates/acquisition-cli/Cargo.toml; }
run_case 'a root named by two [[test]] entries'                  refuse 'names tests/main.rs in 2 [[test]] entries' second_entry
run_case 'the layout as it stands'                               pass   'ok      layout' none

echo '== the code: a test spawns a workspace binary through the harness (C122, #87)'
in_tests()   { printf '%b' "$2" >>"$1"; }   # <file> <rust appended>
cli_test()   { in_tests crates/acquisition-cli/tests/main.rs "$1"; }
BIN='CARGO_BIN_'; BIN+='EXE_acq'   # built, so no source here holds the name whole
run_case 'a test names the binary'                               refuse 'names CARGO_BIN_EXE_ outside the harness' cli_test "\nfn zz() -> &'static str { env!(\"$BIN\") }\n"
run_case 'a test spawns by a path'                               refuse 'not an allowed system tool' cli_test '\nfn zz(p: &std::path::Path) { let _ = std::process::Command::new(p); }\n'
run_case 'a test spawns by a path on the next line'              refuse 'not an allowed system tool' cli_test '\nfn zz(p: &std::path::Path) {\n    let _ = std::process::Command::new(\n        p,\n    );\n}\n'
run_case 'a test spawns a literal path'                         refuse 'not an allowed system tool' cli_test '\nfn zz() { let _ = std::process::Command::new("target/debug/acqd"); }\n'
run_case 'a test spawns a binary by its name'                    refuse 'not an allowed system tool' cli_test '\nfn zz() { let _ = std::process::Command::new("acqd"); }\n'
run_case 'a test spawns a shell'                                 refuse 'spawns through a shell'     cli_test '\nfn zz() { let _ = std::process::Command::new("sh"); }\n'
run_case 'a test runs a system tool by name'                     pass   'ok      spawns'            cli_test '\nfn zz() { let _ = std::process::Command::new("kill"); }\n'
run_case 'a comment names the binary'                            pass   'ok      spawns'            cli_test "\n// the binary is $BIN, through the harness\n"
run_case 'the harness names the binary and spawns it by a path'  pass   'ok      spawns'            in_tests crates/acquisition-cli/tests/harness/mod.rs "\nfn zz() { let _ = Command::new(env!(\"$BIN\")); }\n"
run_case 'the daemon crate'"'"'s tests, which cannot link the harness' pass 'ok      spawns'           in_tests crates/acquisition-daemon/tests/main.rs '\nfn zz(p: &std::path::Path) { let _ = Command::new(p); }\n'

echo '== the code: the routes whose first send carries no probe are one set (C159)'
drift() {  # drift <file> <old> <new>: an exact-once substitution in a copy of the set
  python3 - "$1" "$2" "$3" <<'PY'
import pathlib, sys
p = pathlib.Path(sys.argv[1]); s = p.read_text()
assert s.count(sys.argv[2]) == 1, 'drift anchor not found once: ' + sys.argv[2][:60]
p.write_text(s.replace(sys.argv[2], sys.argv[3]))
PY
}
CLIENT=crates/acquisition-client/tests/harness/mod.rs
run_case 'the set and its two copies as they stand'              pass   'ok      exempt' none
run_case 'the client harness skips a route the daemon probes'    refuse "EXEMPT  $CLIENT: the journal oracle" drift "$CLIENT" '"oauth-token" | "profile" | "league"' '"oauth-token" | "profile" | "league" | "stash"'
run_case 'the daemon declares a route no copy names'             refuse 'EXEMPT  tools/tracer-verify.py: NO_PROBE is' drift crates/acquisition-daemon/src/daemon/routes.rs '&["profile", "league"]' '&["profile", "league", "character"]'
run_case 'a copy renamed past the reader'                        refuse 'EXEMPT  tools/tracer-verify.py holds NO_PROBE 0 times' drift tools/tracer-verify.py 'NO_PROBE = {' 'NO_PROBES = {'
PS='NO_PROBE = {"oauth-token", "profile", "league"}'
run_case 'a verifier adds a single-quoted route'                 refuse "EXEMPT  tools/tracer-verify.py: NO_PROBE is ['league', 'oauth-token', 'profile', 'stash']" drift tools/tracer-verify.py "$PS" "NO_PROBE = {\"oauth-token\", \"profile\", \"league\", 'stash'}"
run_case 'a verifier adds a member that is no string'            refuse "EXEMPT  tools/tracer-verify.py: NO_PROBE reads \`\"oauth-token\", \"profile\", \"league\", 7\`" drift tools/tracer-verify.py "$PS" 'NO_PROBE = {"oauth-token", "profile", "league", 7}'
run_case 'the client harness adds a raw-string route'            refuse "EXEMPT  $CLIENT: the journal oracle's matches! of the routes it does not probe reads \`\"oauth-token\" | \"profile\" | \"league\" | r\"stash\"\`" drift "$CLIENT" '"oauth-token" | "profile" | "league"' '"oauth-token" | "profile" | "league" | r"stash"'

echo '== the code: every tokio timer in the daemon sleeps through its clock (C160), every blocking task counted (C158)'
KINDS=crates/acquisition-daemon/src/daemon/kinds.rs AUTH=crates/acquisition-daemon/src/auth.rs
TAIL='#[cfg(test)]
mod tests {'
SLEEP='tokio::time::sleep(std::time::Duration::ZERO)'
# The lines each refusal must name, read from the files as they stand: an
# item appended after kinds.rs's last line and its blank lands two lines on;
# auth.rs's tail module opens at its `#[cfg(test)]` before `mod tests {`.
appended=$(( $(wc -l <"$KINDS") + 2 ))
tail_at=$(awk 'prev == "#[cfg(test)]" && $0 == "mod tests {" { print NR - 1 } { prev = $0 }' "$AUTH")
run_case 'the timers as they stand'                              pass   'ok      timers' none
run_case 'a timer in a production line'                          refuse "TIMER   $KINDS:$appended sleeps on tokio's own timer" in_tests "$KINDS" "\nasync fn zz() { $SLEEP.await; }\n"
run_case 'a timer before the tail test module, the module kept'  refuse "TIMER   $AUTH:$tail_at sleeps on tokio's own timer" drift "$AUTH" "$TAIL" "fn zz() { let _ = $SLEEP; }
$TAIL"
run_case 'a timer under a test attribute that is no module'      refuse "TIMER   $KINDS:$((appended + 1)) sleeps on tokio's own timer" in_tests "$KINDS" "\n#[cfg(test)]\nasync fn zz() { $SLEEP.await; }\n"
run_case 'a function with its own brace after the tail module'   refuse "TIMER   $AUTH:$tail_at opens a #[cfg(test)] module whose closing brace at column zero is not the file's last line" in_tests "$AUTH" "\nfn zz() {\n    let _ = $SLEEP;\n}\n"
run_case 'the timer module imported, its sleep called bare'        refuse "TIMER   $KINDS:$((appended + 1)) sleeps on tokio's own timer" in_tests "$KINDS" '\nuse tokio::time;\nasync fn zz() { time::sleep(std::time::Duration::ZERO).await; }\n'
run_case 'the timer module in a tokio group, its timeout called'  refuse "TIMER   $KINDS:$appended imports tokio's timers" in_tests "$KINDS" '\nuse tokio::{sync, time};\nasync fn zz() { let _ = time::timeout(std::time::Duration::ZERO, async {}).await; }\n'
run_case 'the tokio crate renamed, a timer through the alias'     refuse "TIMER   $KINDS:$appended renames the tokio crate" in_tests "$KINDS" '\nuse tokio as runtime;\nasync fn zz() { runtime::time::sleep(std::time::Duration::ZERO).await; }\n'
run_case 'a second blocking task'                                refuse "BLOCKING $KINDS:$appended spawns a blocking task outside Daemon::blocking" in_tests "$KINDS" '\nfn zz() { let _ = tokio::task::spawn_blocking(|| ()); }\n'

echo '== the code: shapes that must pass'
dup() { adddep crates/acquisition-store/Cargo.toml "duplicate-helper = { path = \"$scratch/x/dup1\" }"; adddep crates/acquisition-cli/Cargo.toml "duplicate-helper = { path = \"$scratch/x/dup2\", version = \"0.2.0\" }"; }
run_case 'same name, two versions: store v1, cli v2 → protocol'  pass   'ok      dependencies' dup
run_case 'an excluded path crate with a dev-only path dependency' pass  'ok      dependencies' adddep crates/acquisition-plan/Cargo.toml "outside = { path = \"$scratch/x/outside\" }"
# A frontend is a bin-only package: Cargo drops a dependency on it as
# invalid ("missing a lib target") and resolves no edge, so nothing can
# link a frontend and the daemon's rule against one cannot be staged
# today. The case documents the fact; it fails the day a frontend gains a
# library target (the Tauri GUI's shape), when the rule earns a breaker.
run_case 'the daemon declares a bin-only frontend: Cargo drops it, nothing links' pass 'ok      dependencies' adddep crates/acquisition-daemon/Cargo.toml 'acquisition-cli = { path = "../acquisition-cli" }'

echo '== the tool: the table reader answers wrongly, the staged plan → helper → core path standing'
staged() { plan_links_helper '[dependencies]\nacquisition-daemon = { path = "../acquisition-daemon" }\n'; }
with_staged() { staged && "$@"; }
run_case 'the plan→core row replaced by a duplicate row'         refuse 'differs from the graph at row' with_staged shadow_table "perl -ne 'next if /^closure\\tacquisition-plan\\tacquisition-daemon\\t/; print; print if /^closure\\tacquisition-plan\\tacquisition-helper\\t/'"
run_case 'the row replaced by a fabricated row'                  refuse 'differs from the graph at row' with_staged shadow_table "perl -ne 'next if /^closure\\tacquisition-plan\\tacquisition-daemon\\t/; print; END { print \"closure\\tx\\ty\\tz\\tw\\tv\\n\" }'"
run_case 'two rows swapped, nothing lost'                        refuse 'differs from the graph at row' with_staged shadow_table "perl -e '@l=<>; (\$l[100],\$l[101])=(\$l[101],\$l[100]); print @l'"
run_case 'the dependency name of the row renamed'                refuse 'differs from the graph at row' with_staged shadow_table "perl -pe 's/^closure\\tacquisition-plan\\tacquisition-daemon\\t/closure\\tacquisition-plan\\tmasked-core\\t/'"
run_case 'the member name of the row renamed'                    refuse 'differs from the graph at row' with_staged shadow_table "perl -pe 's/^closure\\tacquisition-plan\\tacquisition-daemon\\t/closure\\tmasked-plan\\tacquisition-daemon\\t/'"
run_case 'a direct row'"'"'s dependency name renamed'             refuse 'differs from the graph at row' with_staged shadow_table "perl -pe 's/^direct\\tacquisition-plan\\tnormal\\tacquisition-store\\t/direct\\tacquisition-plan\\tnormal\\tmasked-store\\t/'"
run_case 'only the path column altered (diagnostic, unread)'     refuse "$TR" with_staged shadow_table "perl -pe 's/(^closure\\tacquisition-plan\\tacquisition-daemon\\t.*\\t).*$/\\1masked path/'"
run_case 'the self rows only'                                    refuse 'rows, the graph has' with_staged shadow_table "perl -ne 'print if /^closure\\t(acquisition-[a-z]+)\\t\\1\\t/'"
run_case 'every row two or more steps deep dropped'              refuse 'rows, the graph has' with_staged shadow_table "grep -v ' → .* → '"
run_case 'the direct rows dropped'                               refuse 'rows, the graph has' with_staged shadow_table "grep -v '^direct'"
run_case 'the table empty, exit 0'                               refuse 'rows, the graph has' with_staged shadow_table 'sed d'

echo '== the tool: the metadata partial, or the tools absent'
capture() { staged && { cargo metadata --format-version 1 --all-features --offline >"$scratch/staged.json" 2>/dev/null || cargo metadata --format-version 1 --all-features >"$scratch/staged.json"; }; }
no_node() { capture && jq '.resolve.nodes |= map(select(.id | test("acquisition-helper") | not))' "$scratch/staged.json" >"$scratch/no-node.json" && shadow_meta "$scratch/no-node.json"; }
no_pkg()  { capture && jq '.packages |= map(select(.name != "acquisition-helper"))' "$scratch/staged.json" >"$scratch/no-pkg.json" && shadow_meta "$scratch/no-pkg.json"; }
run_case 'a member node missing from the resolve'                refuse 'a workspace member is not a node' no_node
run_case 'a package entry missing'                               refuse 'a node has no package entry' no_pkg
run_case 'the table jq answers nothing'                          refuse 'rows, the graph has' with_staged tool '([.packages[] | {key: .id, value: .name}] | from_entries) as $name
    | ([.resolve.nodes[] | {key: .id, value: .deps}] | from_entries) as $deps
    | ([.workspace_members[] as $m' 'empty | ([.packages[] | {key: .id, value: .name}] | from_entries) as $name
    | ([.resolve.nodes[] | {key: .id, value: .deps}] | from_entries) as $deps
    | ([.workspace_members[] as $m'
nojq() { mkdir -p "$scratch/nojq"; printf '#!/bin/sh\nexit 127\n' >"$scratch/nojq/jq"; chmod +x "$scratch/nojq/jq"; tool 'cd "$(dirname "$0")/.."' "cd \"\$(dirname \"\$0\")/..\"; export PATH=\"$scratch/nojq:\$PATH\""; }
run_case 'jq absent'                                             refuse 'jq failed or is not installed' with_staged nojq
run_case 'cargo metadata misspelled, both calls'                 refuse 'cargo metadata failed' with_staged tool "$META_CMD" "${META_CMD//cargo metadata/cargo metadataa}"

echo '== the config: an excluded mutant stands where its pattern says (check 16, C200)'
KINDS_RS=crates/acquisition-daemon/src/daemon/kinds.rs
MOVED='no longer holds'
# Nothing is excluded today. The operator cases stage an exclusion on an
# operator of the examined kinds, and the guard cases one on a guard of
# the examined choke point, each place read from the source, never typed
# here: a typed line would fail this suite on the day the line moves.
OP_SRC='|(held, _)| *held != path'
OP=$(python3 -I - "$KINDS_RS" "$OP_SRC" <<'PY'
import sys
lines = open(sys.argv[1], encoding="utf-8").read().splitlines()
at = [(n, l.index(sys.argv[2])) for n, l in enumerate(lines, 1) if sys.argv[2] in l]
if len(at) == 1:
    n, c = at[0]
    print(f"{n}:{c + sys.argv[2].index('!=') + 1}")
PY
)
staged_operator() { [[ -n $OP ]] && drift .cargo/mutants.toml 'exclude_re = [' 'exclude_re = [
    '"'"'kinds\.rs:'"$OP"': replace != with == in Daemon::record$'"'"','; }
operator_changed() { staged_operator && drift $KINDS_RS "$OP_SRC" '|(held, _)| *held == path'; }
GUARD_SRC='Ok((status, body)) if !(status.is_success() && body.is_err()) =>'
GUARD_AT=$(python3 -I - "$CHOKE_RS" "$GUARD_SRC" <<'PY'
import sys
lines = open(sys.argv[1], encoding="utf-8").read().splitlines()
at = [(n, l.index(sys.argv[2])) for n, l in enumerate(lines, 1) if sys.argv[2] in l]
if len(at) == 1:
    n, c = at[0]
    print(f"{n}:{c + len(sys.argv[2].split(' if ', 1)[0]) + len(' if ') + 1}")
PY
)
staged_guard() { [[ -n $GUARD_AT ]] && drift .cargo/mutants.toml 'exclude_re = [' 'exclude_re = [
    '"'"'choke\.rs:'"$GUARD_AT"': replace match guard \!\(status\.is_success\(\) && body\.is_err\(\)\) with true in heard_of$'"'"','; }
guard_moved()      { staged_guard && inside $CHOKE_RS '    pub fn check(&self, route: &str) -> Result<(), Duration> {'$'\n' '        // breaker: one line more'$'\n'; }
guard_renamed()    { staged_guard && drift $CHOKE_RS "$GUARD_SRC" 'Ok((status, body)) if !(status.is_redirection() && body.is_err()) =>'; }
guard_lengthened() { staged_guard && drift $CHOKE_RS "$GUARD_SRC" 'Ok((status, body)) if !(status.is_success() && body.is_err()) && status.as_u16() != 204 =>'; }
run_case 'the exclusions as they stand'                          pass   'ok      excluded mutants' none
run_case 'a guard staged where it stands'                        pass   'ok      excluded mutants' staged_guard
run_case 'a line added above an excluded guard'                  refuse "$MOVED \`!(status.is_success() && body.is_err())\`" guard_moved
run_case 'an excluded guard renamed where it stands'             refuse "$MOVED \`!(status.is_success() && body.is_err())\`" guard_renamed
run_case 'an excluded guard lengthened where it stands'          refuse "$MOVED \`!(status.is_success() && body.is_err())\`" guard_lengthened
run_case 'an operator staged where it stands'                    pass   'ok      excluded mutants' staged_operator
run_case 'an excluded operator changed where it stands'          refuse "$KINDS_RS:$OP $MOVED \`!=\`" operator_changed
run_case 'an exclusion of a whole function'                      refuse 'replaces or deletes something this check cannot place' drift .cargo/mutants.toml 'exclude_re = [' 'exclude_re = [
    '"'"'choke\.rs:354:9: replace ChokePoint::sleep with \(\)$'"'"','
run_case 'an exclusion whose escape is a class, not a character' refuse 'replaces or deletes something this check cannot place' drift .cargo/mutants.toml 'exclude_re = [' 'exclude_re = [
    '"'"'kinds\.rs:1:1: replace \s!= with == in Daemon::record$'"'"','
run_case 'an exclusion that names no line'                       refuse 'an exclusion names its line' drift .cargo/mutants.toml 'exclude_re = [' 'exclude_re = [
    '"'"'replace > with >= in Limiter::statuses$'"'"','

echo '== the code: a facts file is opened by its account'"'"'s entry (check 17, C201)'
FA='a facts file is named by its username outside the store'"'"'s index module'
run_case 'the facts files as they stand'                         pass   'ok      facts files' none
run_case 'a frontend opens a facts file by its username'         refuse "$FA" words crates/acquisition-cli/src/zz_breaker.rs 'fn f(dir: &std::path::Path) { let _ = acquisition_store::index::account_path(dir, "Alice#1234"); }\n'
run_case 'the daemon opens a facts file by its username'         refuse "$FA" words crates/acquisition-daemon/src/zz_breaker.rs 'use acquisition_store::index::account_path;\n'
run_case 'an example opens a facts file by its username'         refuse "$FA" words crates/acquisition-store/examples/zz_breaker.rs 'fn main() { let _ = acquisition_store::index::account_path; }\n'
run_case 'a test names the file a username gives'                pass   'ok      facts files' words crates/acquisition-daemon/src/daemon/tests/zz_breaker.rs 'fn f(dir: &std::path::Path) { let _ = acquisition_store::index::account_path(dir, "Alice#1234"); }\n'
run_case 'a name that only contains it'                          pass   'ok      facts files' words crates/acquisition-cli/src/zz_breaker.rs 'fn my_account_path() {}\n'

echo '== the code: the programs that hold a corpus declare their allocator (check 18, C213)'
AL='`#[global_allocator]` stands once in each of crates/acquisition-cli/src/main.rs'
run_case 'the allocators as they stand'                          pass   'ok      allocator' none
run_case 'the CLI declares none and still links the crate'       refuse "$AL" drift crates/acquisition-cli/src/main.rs '#[global_allocator]
' ''
run_case 'the window declares none and still links the crate'    refuse "$AL" drift crates/acquisition-desktop/src/main.rs '#[global_allocator]
' ''
run_case 'a program that declares it drops the edge'             refuse 'mimalloc               is linked by no acquisition-mcp in a normal edge' drift crates/acquisition-mcp/Cargo.toml 'mimalloc.workspace = true
' ''
run_case 'the MCP server declares the system'"'"'s'                refuse "$AL" drift crates/acquisition-mcp/src/main.rs 'static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;' 'static ALLOCATOR: std::alloc::System = std::alloc::System;'
run_case 'the daemon declares one'                               refuse "$AL" words crates/acquisition-daemon/src/zz_breaker.rs '#[global_allocator]\nstatic A: std::alloc::System = std::alloc::System;\n'
run_case 'a program declares a second'                           refuse "$AL" words crates/acquisition-mcp/src/zz_breaker.rs '#[global_allocator]\nstatic A: std::alloc::System = std::alloc::System;\n'
run_case 'an example declares one'                               refuse "$AL" words crates/acquisition-search/examples/zz_breaker.rs '    #[global_allocator]\nstatic A: std::alloc::System = std::alloc::System;\nfn main() {}\n'
run_case 'a comment that names the attribute'                    pass   'ok      allocator' words crates/acquisition-mcp/src/zz_breaker.rs '// no `#[global_allocator]` here\n'

echo '== the tools: a mock world has one definition (check 19, C88, C122)'
HAND="a mock world's variables are set by hand"
LEAK="the mock world's own test fails"
run_case 'the definition as it stands'                           pass   'ok      mock world' none
run_case 'a tool names the mock provider itself'                 refuse "$HAND" words tools/zz_breaker.py 'env = dict(os.environ, ACQ_PROVIDER="mock")\n'
run_case 'a tool turns the keyring off in a mapping'             refuse "$HAND" words tools/zz_breaker.py 'MOCK = {"ACQ_NO_KEYRING": "1"}\n'
run_case 'a tool turns the keyring off with an empty value'      refuse "$HAND" words tools/zz_breaker.py 'env["ACQ_NO_KEYRING"] = ""\n'
run_case 'a shell tool turns the keyring off with an empty value' refuse "$HAND" words tools/zz_breaker.py 'export ACQ_NO_KEYRING=\n'
run_case 'a shell tool sets the keyring off to a value that begins with =' refuse "$HAND" words tools/zz_breaker.py 'export ACQ_NO_KEYRING==disabled\n'
run_case 'a shell tool appends to the keyring'"'"'s knob'        refuse "$HAND" words tools/zz_breaker.py 'ACQ_NO_KEYRING+=1\n'
run_case 'a shell tool appends the mock provider'                refuse "$HAND" words tools/zz_breaker.py 'ACQ_PROVIDER+=mock\n'
run_case 'a file that only names the keyring'"'"'s knob'         pass   'ok      mock world' words tools/zz_breaker.py '# ACQ_NO_KEYRING is the definition'"'"'s to set\n'
run_case 'a file named like the tracer rung'"'"'s'               refuse "$HAND" words tools/tracer-rung-zz_breaker.sh 'export ACQ_PROVIDER=mock\n'
run_case 'a shell that evaluates whatever the generator answers' refuse 'evaluates a failed answer' words .claude/skills/mock-session/zz_breaker.md 'eval "$(python3 -I tools/mock_world.py env W)"\n'
run_case 'a skill lists the exports again'                       refuse "$HAND" words .claude/skills/mock-session/zz_breaker.md 'export ACQ_PROVIDER=mock\n'
run_case 'a tool that names the real provider'                   pass   'ok      mock world' words tools/zz_breaker.py 'env.update(ACQ_PROVIDER="ggg")\n'
run_case 'the definition clears no knob by prefix'               refuse "$LEAK" drift tools/mock-world.json '["ACQ_", ' '["ZZ_", '
run_case 'the definition has lost a value'                       refuse "$LEAK" drift tools/mock-world.json ', "ACQ_NO_KEYRING": "1"' ''
run_case 'a tool hands on the caller'"'"'s environment whole'    refuse "$LEAK" drift tools/window-bar.py 'env=mock_world.env(work, ACQ_NO_SPAWN="1")' 'env=dict(os.environ, **mock_world.values(work))'

echo
printf 'part %d of %d, %d of %d cases: %d ok, %d failed\n' "$part" "$parts" "$((pass + failed))" "$cases" "$pass" "$failed"
((failed == 0 && pass > 0))
