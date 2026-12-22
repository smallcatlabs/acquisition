#!/usr/bin/env bash
# arch-check.sh — the structure half of the quality gate: what links what,
# and who reads a group's meaning. The checks are numbered as code and
# records cite them:
#
#   5. Dependency direction: the layer rules as edges the crates cannot
#      cross, read from `cargo metadata` — the edge table
#      (the packet, note 18 §2.1 at decda84e; C1) for every crate that
#      exists: the protocol crate's purity (serde only), the store's
#      blindness to everything above it, the planner's and the client's
#      independence from the daemon, the daemon's from the client, the
#      planner and any frontend, and the daemon named by no package but
#      itself — each forbidden edge refused at any depth; the
#      dependencies one crate alone links, one table of rows: reqwest by
#      the transport crate (C161), rusqlite by the store (C48), keyring
#      by the daemon (invariant 5), mimalloc by the three programs that
#      hold a corpus (C213), each in a normal or build edge, with the dev
#      edges its row allows; and the
#      one HTTP client's crate
#      (C161): the transport crate, which links no member and which no
#      member but the daemon links, and no member reaching any HTTP
#      client by another road; and the limiter's crate (C1, C15), which
#      links the protocol crate and no other member, no runtime and no
#      HTTP crate, and which no member but the daemon links; and the TLS
#      stack the one HTTP client
#      presents (C169), as far as a manifest, the graph and the source
#      decide it: the two declared reqwest lines, the release line,
#      source and resolved features of reqwest and rustls, the release
#      line and source of ring and webpki-roots, and no TLS option or
#      crypto provider named in the transport's or the daemon's source;
#      and the loopback listener's crate (C207), which links no member,
#      which no member but the CLI and the desktop program links, and
#      which the daemon's, the search's and the window's lists name; and
#      the crate of a resident window's rules (C208), which links the
#      search and the store and no runtime, listener, client or verbs,
#      which no member but the desktop program links, and whose sources
#      open no door and read no clock.
#
#   7. One reader of a group's meaning: outside the search crate's modules
#      that build, print and validate the query tree, and the one that
#      computes what a line's group means, no source file names a
#      group's tree (`group.rs`).
#
#   8. The test layout (C122): under a crate's `tests/`, at most one file
#      calls no `session(` — the crate's one binary of modules — and every
#      other is a binary that sets the process environment, none of them
#      a module of the plain one; and the binaries Cargo builds are those
#      files, the manifest's `[[test]]` list naming each where it turns
#      discovery off, and discovery off wherever a file lists modules.
#
#   9. A test spawns a workspace binary through the harness (C122): under
#      a crate's `tests/`, outside `harness/`, no file names
#      `CARGO_BIN_EXE_` and every `Command::new(` names an allowed system
#      tool (`kill`, `ps`); the daemon crate's tests excepted.
#
#  10. Every blocking task the daemon spawns is counted (C158): under
#      `crates/acquisition-daemon/src`, outside `tests/` and comment
#      lines, `spawn_blocking` is written once, in `Daemon::blocking`,
#      the helper that counts it for a door scenario's park hook.
#
#  11. The routes whose first send carries no probe are one set (C159):
#      each copy outside the daemon crate (the client harness's journal
#      oracle, the live-run verifier) holds the set the daemon's
#      `NO_HEAD_ROUTES` and `TOKEN_ROUTE` compose.
#
#  12. Every tokio timer in the daemon sleeps through its clock (C160):
#      under `crates/acquisition-daemon/src`, outside `tests/` and
#      comment lines, tokio's timers are named, under any spelling (a
#      path, an import, a `time::` path an import makes), only inside
#      `impl Clock for SystemClock` and inside a file's tail test module.
#
#  13. Retired: reqwest in the one transport's file is now held
#      by check 5's transport edges and by the daemon having no normal
#      dependency on reqwest, which the compiler holds.
#
#  15. One production transport (invariant 1): outside the
#      transport crate, `Production` is named on one code line, in
#      `ChokePoint::with_clock_and_rails`, which the daemon's production
#      source calls once, in `Builder::build`; and the daemon's production
#      source names the transport crate in the choke point's file alone,
#      which re-exports it to the tests alone.
#
#  14. One test clock: under a crate's `tests/`, in every file that
#      reaches the process harness, outside `harness/`, no code line reads
#      the wall clock (`acquisition_store::now`, `store::now`, an import
#      of it, `SystemTime::now`): test code reads the harness's `now`, the
#      instant every child the test spawns reads as its own.
#
#  16. An excluded mutant stands where its pattern says (C200): every
#      `exclude_re` of `.cargo/mutants.toml` names one examined file, a
#      line and a column, and the source there begins with the operator
#      or the match guard the pattern names.
#
#  17. A facts file is opened by its account's entry (C201): no
#      production source and no example outside the store's index module
#      names the file a username gives.
#
#  18. The programs that hold a corpus declare their allocator (C213):
#      `#[global_allocator]` stands once in each of the `main.rs` of
#      `acq`, `acq-mcp` and `acq-desktop`, over a static of mimalloc's,
#      and nowhere else in the crates' sources. Check 5's rows hold who
#      links the crate; this holds that each program that links it
#      allocates through it, and that no other program declares one.
#
#  19. A mock world's environment has one definition (C88, C122):
#      `tools/mock-world.json`, read by `tools/mock_world.py` and by the
#      tests' harness. Under `tools/` and `.claude/skills/` nothing else
#      names the mock provider or turns the keyring off for a program it
#      starts, but the tracer rung's two scripts, whose rehearsal keeps its
#      login in the keyring as a live run does, and the preflight's
#      breakers, which stage the knob to see it refused, and the world's
#      own test, which writes the values out; no shell evaluates the
#      generated lines without reading whether there are any; and
#      `tools/mock_world_test.py` passes: no variable the caller's shell
#      holds under a cleared prefix reaches a program started through it.
#
# Exit 1 on any failure; the report names each offender.
set -euo pipefail
cd "$(dirname "$0")/.."

fail=0

# ---- 5. dependency direction ------------------------------------------
# The four-layer rule (C34), the planner's home (C39) and the daemon as
# its own artifact (C1, C13, C82) are enforced by what links what, not by
# discipline: the daemon crate (`acquisition-daemon`, binary `acqd`)
# links the protocol crate and the store — never the client crate, the
# planner or a frontend — and never names the intent API (it writes facts
# through the store and reads nothing else); no package but the daemon
# names the daemon, so a frontend cannot be in-process with it (C13) and
# the client crate cannot embed it; the client crate links the protocol
# crate, the store (the world, C83) and tokio, never the daemon or the
# planner, so a client or locator edit recompiles no daemon; the store
# crate links none of them and no HTTP client, so a store read cannot
# initiate traffic (C41); the protocol crate — the daemon's contract as a
# frontend sees it — links serde and serde_json, nothing else (sha2 at
# build time only), because a dependency there is every frontend's and
# the daemon's both, and the revision it computes must move only when
# the contract does (§2.1); the planner links the protocol crate and the
# store, never the daemon or the client (§2.1: every path it needs from
# the daemon is the wire's or the vocabulary's, so a planner that links
# the daemon has grown a third door); the search crate links the store,
# and the planner once a query reads the effective price, never the
# daemon, the client, a frontend, an HTTP client or an async runtime, and
# neither the daemon nor the planner links it — a plan takes item ids,
# never a query, and a search edit recompiles no daemon (C89). The verbs
# crate (`acquisition-verbs`, C1, C46) holds what needs the
# daemon and the store together and links the client, the protocol
# crate, the store, the planner and the search; a frontend may link it,
# and nothing below it may. It needs no list of its own: each lower
# crate's list already refuses, at any depth, a crate the verbs crate
# links, and the daemon's `only_self` and its client entry cover the
# daemon in both directions.
#
# One graph, from Cargo: the `resolve` section of `cargo metadata
# --all-features` — every package Cargo resolves for this workspace with
# every member feature on and no platform filter, so every optional edge
# a member can activate is present, and an optional edge nothing can
# activate is absent because no build can link it either. The edges are
# the union over targets, on purpose: a target predicate is not followed
# along a path, so `plan → helper` under `cfg(unix)` with `helper → daemon`
# under `cfg(windows)` is refused although no single target links the
# two — the boundary is what the manifests declare, not what one
# platform happens to build (the conservative reading). Vertices are
# package ids, never names: the same
# name at two versions is two vertices, and a name is used only to state
# a rule and to print. Edges carry their kinds; the closure walks normal
# and build edges at every depth and dev edges from the root only, since
# Cargo links no one else's dev-dependencies. Membership is
# `.workspace_members`, never a guess from the package's source.
#
# Never the manifest's text (a lexical parser misses valid forms); never
# `cargo tree` (the host's active closure under default features misses a
# `cfg(windows)` edge and an optional one);
# never the declared table of `packages[].dependencies` (an inactive
# optional dependency is declared but has no package entry, so its own
# edges are invisible). This check's recurring fault is a reader whose
# empty or partial answer satisfies every rule. So the graph is read
# twice, by two jq programs whose exit
# status is checked directly and whose answers must agree row by row.
# The first proves the graph whole — every member is a node, every edge
# lands on a node, every node has a package — and names, by a set
# fixpoint of its own, every fact the table must hold, by package id,
# sorted. The second walks the graph and emits the table in that order.
# Bash compares the two by identity and by name with builtins alone —
# no awk, grep or comm in a process substitution can answer for it — so
# a missing row, a duplicate in its place, a fabricated row, an extra
# one, or a name that does not belong to its id all refuse; then every
# package the rules are about must have its own row with every direct
# edge inside its closure. The rules read the names so authenticated;
# the path beside a row is printed on a hit and never read. What remains
# is a reader that forges a whole table, its identities and its names to
# match: a consistent lie, accepted. `tools/arch-check-breakers.sh`
# stages every case above and requires the refusal that names it; run
# it whenever an edge is added here.
meta=$(mktemp)
if ! cargo metadata --format-version 1 --all-features --offline >"$meta" 2>/dev/null \
   && ! cargo metadata --format-version 1 --all-features >"$meta"; then
  echo 'EDGE    cargo metadata failed — the dependency graph could not be read'
  rm -f "$meta"; exit 1
fi
# The graph must be whole before it is read, and the first reader states
# what the table must contain: after `whole`, one line per fact, by
# package id, sorted, each carrying the names the rules will read —
# `direct <member id> <kind> <dep id> <member> <name>` and `closure
# <member id> <dep id> <member> <name>` — from a set fixpoint and an
# id-to-name map of its own.
if ! partial=$(jq -r '
    ([.resolve.nodes[]?.id] | unique) as $nodes
    | ([.packages[].id] | unique) as $pkgs
    | ([.resolve.nodes[]? | {key: .id, value: .deps}] | from_entries) as $deps
    | ([.packages[] | {key: .id, value: .name}] | from_entries) as $name
    | def reach($m): reduce range(0; 10000) as $_ (
        { seen: [$m], front: ([$deps[$m][] | .pkg] | unique) };
        if .front == [] then . else
          (.seen + .front) as $seen
          | .front = (([ .front[] | $deps[.][] | select(any(.dep_kinds[]; .kind != "dev")) | .pkg ] | unique) - $seen)
          | .seen = $seen
        end) | .seen;
    if (.workspace_members | length) == 0 then "no workspace member"
      elif ($nodes | length) == 0 then "no resolve graph"
      elif any(.workspace_members[]; . as $m | ($nodes | index($m)) == null) then "a workspace member is not a node"
      elif any(.resolve.nodes[].deps[].pkg; . as $d | ($nodes | index($d)) == null) then "an edge lands on no node"
      elif any($nodes[]; . as $n | ($pkgs | index($n)) == null) then "a node has no package entry"
      else "whole",
        ([.workspace_members[] as $m | $deps[$m][] | .pkg as $d | .dep_kinds[] | [$m, (.kind // "normal"), $d]] | sort | .[] | "direct\t\(.[0])\t\(.[1])\t\(.[2])\t\($name[.[0]])\t\($name[.[2]])"),
        ([.workspace_members[] as $m | reach($m)[] | [$m, .]] | sort | .[] | "closure\t\(.[0])\t\(.[1])\t\($name[.[0]])\t\($name[.[1]])")
      end' "$meta"); then
  echo 'EDGE    jq failed or is not installed — the dependency graph could not be read'
  rm -f "$meta"; exit 1
fi
if [[ $partial != "whole"* ]]; then
  printf 'EDGE    the metadata is partial (%s) — the dependency graph could not be read\n' "$partial"
  rm -f "$meta"; exit 1
fi
# The table, one tab-separated line per fact, in the first reader's order
# (direct rows by member id, kind, dep id; closure rows by member id,
# dep id); ids and names are compared, the path is diagnostic only:
#   direct  <member> <kind> <name> <member id> <dep id>
#   closure <member> <name> <member id> <dep id> <path by names>
if ! table=$(jq -r '
    ([.packages[] | {key: .id, value: .name}] | from_entries) as $name
    | ([.resolve.nodes[] | {key: .id, value: .deps}] | from_entries) as $deps
    | ([.workspace_members[] as $m | $deps[$m][] | .pkg as $d | .dep_kinds[] | [$m, (.kind // "normal"), $d]]
       | sort | .[] | "direct\t\($name[.[0]])\t\(.[1])\t\($name[.[2]])\t\(.[0])\t\(.[2])"),
      ([.workspace_members[] as $m
        | { seen: {($m): $name[$m]}, queue: [ $deps[$m][] | .pkg ], from: {} }
        | .from = ([ $deps[$m][] | {key: .pkg, value: $m} ] | from_entries)
        | until(.queue == [];
            .queue[0] as $x | .queue |= .[1:]
            | if .seen[$x] then . else
                .seen[$x] = (.seen[.from[$x]] + " → " + $name[$x])
                | reduce ($deps[$x][] | select(any(.dep_kinds[]; .kind != "dev")) | .pkg) as $y
                    (.; if .seen[$y] or .from[$y] then . else .from[$y] = $x | .queue += [$y] end)
              end)
        | .seen | to_entries[] | [$m, .key, .value]]
       | sort | .[] | "closure\t\($name[.[0]])\t\($name[.[1]])\t\(.[0])\t\(.[1])\t\(.[2])")' "$meta"); then
  echo 'EDGE    jq failed reading the dependency graph'
  rm -f "$meta"; exit 1
fi
# The dependencies one crate alone links: each row is the one
# property "D enters the graph through M", which a boundary of its own
# holds (C161: the one HTTP client; C48: the one reader of the SQLite
# schema; invariant 5: the one keeper of the tokens; C213: a program's
# allocator, which the programs that declare it link, never a library).
# A row is tab-separated: the dependency, by name at any version; the
# packages whose normal or build edge may link it, space-separated (a
# member, known by its id, or a crate outside the workspace, by its
# name: libsqlite3-sys is rusqlite's, which a row above holds to the
# store); whose dev edge may name it (a member, `any`, or `none`); and
# why. `linked_only_by` below holds each row against every package's
# edges, member or not, so a crate outside the workspace that links D,
# linked by a member, is refused by its own edge; and an empty answer is
# refused, since each package a row names links D in every build.
sole_links=(
  "reqwest	acquisition-transport	acquisition-daemon	reqwest is linked in a normal or build edge by acquisition-transport alone, the one production transport, and as a dev-dependency by the daemon's tests alone; send through the choke point, which owns that transport (C161, C1)"
  "rusqlite	acquisition-store	any	rusqlite is linked in a normal or build edge by acquisition-store alone, the one reader and writer of the SQLite schema, which is no surface; a crate's tests may link it to build a store (C48)"
  "libsqlite3-sys	rusqlite	none	libsqlite3-sys, the SQLite library most bindings build on, is linked by rusqlite alone, which only the store links: a second binding over it is a second reader of the schema (C48)"
  "keyring	acquisition-daemon	none	keyring is linked by acquisition-daemon alone, the one keeper of the refresh tokens, which never rest anywhere else (invariant 5)"
  "mimalloc	acquisition-cli acquisition-mcp acquisition-desktop	none	mimalloc is linked by acquisition-cli, acquisition-mcp and acquisition-desktop alone, the programs that declare it their allocator: a global allocator is a program's, and a library that links one chooses for every program above it (C213)"
  "libmimalloc-sys	mimalloc	none	libmimalloc-sys, the allocator's own code, is linked by mimalloc alone, which only the programs that declare it link (C213)"
)
sole_names=''
for row in "${sole_links[@]}"; do sole_names+="${row%%	*} "; done
# Who links each of those, read whole from the resolve: every package in
# the graph, member or not, with an edge to a package of that name (any
# version), one line per edge kind, `<dependency> <kind> <name> <id>`,
# sorted. The dependent is its package id, never its name alone: a
# package outside the workspace may share a member's name. The member
# table above holds closures, never a third-party package's own edges,
# so this is the one reader of reverse edges.
if ! sole_dependents=$(jq -r --arg names "$sole_names" '
    ([.packages[] | {key: .id, value: .name}] | from_entries) as $name
    | ($names | split(" ") | map(select(. != ""))) as $names
    | [.resolve.nodes[] as $n | $n.deps[] | $name[.pkg] as $d | select($d | IN($names[])) | .dep_kinds[] | "\($d)\t\(.kind // "normal")\t\($name[$n.id])\t\($n.id)"]
    | unique | .[]' "$meta"); then
  echo 'EDGE    jq failed reading who links the dependencies one crate alone links'
  rm -f "$meta"; exit 1
fi
# Who reaches an HTTP client other than through the transport crate
# (invariant 1): for every workspace member but the transport, the
# packages it reaches — its direct edges of every kind, then normal and
# build edges at any depth, as the closure above walks — with the
# transport crate's node never entered, and the daemon's one dev edge to
# reqwest (its tests' socket client, which `linked_only_by` below holds) not
# taken. One `read <member>` line per member walked, then one `reach
# <member> <name> <path by names>` line per package it reaches whose name
# is in `$clients` (a crate that is an HTTP client, or a client's
# connector) or, by a direct edge, in `$wire` (an HTTP implementation
# that serves as well as sends: axum serves the pages over hyper, so it
# is refused only where a member names it, which is the only way a
# member's code can call its client). The rule below refuses any reach
# line, and a read count short of the members.
http_clients='reqwest ureq isahc curl curl-sys surf attohttpc minreq awc hyper-rustls hyper-tls hyper-openssl http-client ehttp'
http_wire='hyper hyper-util h2 h3'
if ! http_reach=$(jq -r --arg transport acquisition-transport --arg dev acquisition-daemon \
    --arg clients "$http_clients" --arg wire "$http_wire" '
    ([.packages[] | {key: .id, value: .name}] | from_entries) as $name
    | ([.resolve.nodes[] | {key: .id, value: .deps}] | from_entries) as $deps
    | ($clients | split(" ")) as $clients
    | ($wire | split(" ")) as $wire
    | ([.workspace_members[] | select($name[.] == $transport)] | first) as $tid
    | if $tid == null then "none" else
      (.workspace_members[] as $m | select($m != $tid)
       | ([$deps[$m][] | .pkg] | map({key: ., value: true}) | from_entries) as $direct
       | { seen: {($m): $name[$m]}, queue: [], from: {} }
       | .queue = [ $deps[$m][] | select(.pkg != $tid)
                    | select(($name[$m] == $dev and $name[.pkg] == "reqwest" and all(.dep_kinds[]; .kind == "dev")) | not)
                    | .pkg ]
       | .from = ([ .queue[] | {key: ., value: $m} ] | from_entries)
       | until(.queue == [];
           .queue[0] as $x | .queue |= .[1:]
           | if .seen[$x] then . else
               .seen[$x] = (.seen[.from[$x]] + " → " + $name[$x])
               | reduce ($deps[$x][] | select(any(.dep_kinds[]; .kind != "dev")) | select(.pkg != $tid) | .pkg) as $y
                   (.; if .seen[$y] or .from[$y] then . else .from[$y] = $x | .queue += [$y] end)
             end)
       | "read\t\($name[$m])",
         (.seen | to_entries[] | select(.key != $m)
          | select(($name[.key] | IN($clients[])) or (($name[.key] | IN($wire[])) and $direct[.key]))
          | "reach\t\($name[$m])\t\($name[.key])\t\(.value)"))
      end' "$meta"); then
  echo 'EDGE    jq failed reading who reaches an HTTP client'
  rm -f "$meta"; exit 1
fi
# What the one client presents in a TLS ClientHello, as far as a manifest
# and the graph decide it (C169), sorted, one line each:
#   `declared <member> <kind> <requirement> <default features> <features>`
#     for every dependency on reqwest a workspace member declares, as its
#     manifest spells it. The resolve below is a union over every edge,
#     the daemon's dev edge among them, so a feature the transport's line
#     dropped would be put back by the dev line and read as present; the
#     declared lines are what a
#     release build takes.
#   `resolved <name> <major.minor> <source> <features>`
#     for every package named reqwest, rustls, ring or webpki-roots in the
#     resolve: the backend and its provider are rustls's features, the
#     root store's choice and the offered protocols (no `http2`, so ALPN
#     names HTTP/1.1 alone) reqwest's, a feature whose name opens `__` (a
#     crate's private plumbing) left out; ring is the provider's code and
#     webpki-roots the root list, held by release line with `-` for their
#     features. The source is `crates.io` or the id's own, so a patched
#     copy at the same version is another line; a second copy of any of
#     the four is a second line.
if ! tls_stack=$(jq -r '
    ([.packages[] | {key: .id, value: .}] | from_entries) as $pkg
    | ([.packages[] | select(.source == null) | . as $m | .dependencies[] | select(.name == "reqwest")
        | "declared \($m.name) \(.kind // "normal") \(.req) \(if .uses_default_features then "default-features" else "no-default-features" end) \(.features | sort | join(","))"]
       + [.resolve.nodes[] | $pkg[.id] as $p | select($p.name == "reqwest" or $p.name == "rustls" or $p.name == "ring" or $p.name == "webpki-roots")
        | "resolved \($p.name) \($p.version | split(".")[0:2] | join(".")) \(if $p.source == "registry+https://github.com/rust-lang/crates.io-index" then "crates.io" else ($p.source // "path") end) \(if $p.name == "reqwest" or $p.name == "rustls" then ([.features[] | select(startswith("__") | not)] | sort | join(",")) else "-" end)"])
    | sort | .[]' "$meta"); then
  echo 'EDGE    jq failed reading the TLS stack'
  rm -f "$meta"; exit 1
fi
rm -f "$meta"
# The two answers must agree row by row, by identity and by name: the
# table's rows, projected to (member id, kind, dep id, member, name) and
# (member id, dep id, member, name), must be exactly the first reader's
# lines in order — a missing row, a duplicate in its place, a fabricated
# row, an extra one, or a row whose name does not belong to its id all
# refuse here, before any rule is consulted (matching counts would pass a
# duplicate standing in for a dropped row; matching ids, a renamed
# dependency the rules then could not find).
# The path column is not compared: it is printed on a hit, never read by
# a rule. Builtins only.
expect=()
IFS=$'\n' read -d '' -ra expect <<<"${partial#whole}" || true
actual=()
while IFS=$'\t' read -r kind a b c d e _; do
  case $kind in
    direct)  actual+=("direct	$d	$b	$e	$a	$c") ;;
    closure) actual+=("closure	$c	$d	$a	$b") ;;
    '')      ;;
    *)       printf 'EDGE    the dependency table has a row of unknown kind (%s) — the table is not the graph\n' "$kind"; exit 1 ;;
  esac
done <<<"$table"
if ((${#expect[@]} == 0)); then
  echo 'EDGE    the first reader named no fact — the graph was not read'; exit 1
fi
if ((${#actual[@]} != ${#expect[@]})); then
  printf 'EDGE    the dependency table has %d rows, the graph has %d — the table is partial\n' "${#actual[@]}" "${#expect[@]}"; exit 1
fi
for ((i = 0; i < ${#expect[@]}; i++)); do
  if [[ ${actual[i]} != "${expect[i]}" ]]; then
    printf 'EDGE    the dependency table differs from the graph at row %d: the graph has "%s", the table "%s" — the table is not the graph\n' \
      "$((i + 1))" "${expect[i]//	/ }" "${actual[i]//	/ }"; exit 1
  fi
done
table=$'\n'"$table"$'\n'
has_row() { [[ $table == *$'\n'"$1"* ]]; }   # has_row <line prefix>: builtins only
named() {  # named <package>: its own rows must be there — itself in its closure, every direct edge in it
  local pkg=$1 kind name
  if ! has_row "closure	$pkg	$pkg	"; then
    printf 'EDGE    the dependency table has no row for %s — the graph was not read\n' "$pkg"
    exit 1
  fi
  while IFS=$'\t' read -r _ _ kind name _; do
    if ! has_row "closure	$pkg	$name	"; then
      printf 'EDGE    %s links %s directly but its closure does not contain it — the graph was not read\n' "$pkg" "$name"
      exit 1
    fi
  done < <(direct_rows "$pkg")
}
direct_rows() {  # direct_rows <package>: the direct rows, builtins only
  local line
  while IFS= read -r line; do
    [[ $line == "direct	$1	"* ]] && printf '%s\n' "$line"
  done <<<"$table"
}
path_to() {  # path_to <package> <name>: how the package reaches the name
  local line k m n mi di path
  while IFS=$'\t' read -r k m n mi di path; do
    [[ $k == closure && $m == "$1" && $n == "$2" ]] && { printf '%s\n' "$path"; return; }
  done <<<"$table"
}
edge_bad=0
forbid() {  # forbid <package> <why> <name>...: refuse any of these names, in any section, at any depth
  local pkg=$1 why=$2; shift 2
  local name direct='' deep='' d
  named "$pkg"
  for name in "$@"; do
    while IFS=$'\t' read -r _ _ _ d _; do [[ $d == "$name" ]] && direct+="$name " && break; done < <(direct_rows "$pkg")
    [[ " $direct" == *" $name "* ]] && continue
    has_row "closure	$pkg	$name	" && deep+="$name "
  done
  if [[ -n $direct ]]; then
    printf 'EDGE    %-22s links %s— %s\n' "$pkg" "$direct" "$why"
    fail=1; edge_bad=1
  fi
  if [[ -n $deep ]]; then
    printf 'EDGE    %-22s links %stransitively — %s\n' "$pkg" "$deep" "$why"
    for name in $deep; do printf '          %s\n' "$(path_to "$pkg" "$name")"; done
    fail=1; edge_bad=1
  fi
}
allow() {  # allow <package> <kind> <name>...: refuse any other direct dependency of that kind
  local pkg=$1 kind=$2; shift 2
  local k name extra='' ok a
  named "$pkg"
  while IFS=$'\t' read -r _ _ k name _; do
    [[ $k == "$kind" ]] || continue
    ok=0; for a in "$@"; do [[ $a == "$name" ]] && ok=1; done
    ((ok)) || extra+="$name "
  done < <(direct_rows "$pkg")
  if [[ -n $extra ]]; then
    printf 'EDGE    %-22s [%s] links %s— the protocol crate is serde-only (§2.1)\n' "$pkg" "$kind" "$extra"
    fail=1; edge_bad=1
  fi
}
member_id() {  # member_id <member>: its package id, from its own closure row
  local k m n mi di
  while IFS=$'\t' read -r k m n mi di _; do
    [[ $k == closure && $m == "$1" && $mi == "$di" ]] && { printf '%s\n' "$mi"; return; }
  done <<<"$table"
}
# The transport edges' helpers (`only_self` and `no_member`, each with
# its allow-list, and `linked_only_by`) identify a package by its id,
# never its name alone.
only_self() {  # only_self <package> <why> [<member>...]: no other member reaches it, at any depth, but those named
  local pkg=$1 why=$2 k m n mi di path bad='' seen=' ' id allowed=' ' a
  shift 2
  named "$pkg"
  id=$(member_id "$pkg")
  for a in "$@"; do named "$a"; allowed+="$(member_id "$a") "; done
  while IFS=$'\t' read -r k m n mi di path; do
    [[ $k == closure && $di == "$id" && $mi != "$id" && $allowed != *" $mi "* && $seen != *" $m "* ]] && { bad+="$m "; seen+="$m "; }
  done <<<"$table"
  if [[ -n $bad ]]; then
    printf 'EDGE    %-22s is linked by %s— %s\n' "$pkg" "$bad" "$why"
    for m in $bad; do printf '          %s\n' "$(path_to "$m" "$pkg")"; done
    fail=1; edge_bad=1
  fi
}
no_member() {  # no_member <package> <why> [<member>...]: it reaches no other workspace member, at any depth, but those named
  local pkg=$1 why=$2 k m n mi di path members=' ' bad='' id allowed=' ' a
  shift 2
  named "$pkg"
  id=$(member_id "$pkg")
  for a in "$@"; do named "$a"; allowed+="$(member_id "$a") "; done
  while IFS=$'\t' read -r k m n mi di _; do [[ $k == closure && $mi == "$di" ]] && members+="$mi "; done <<<"$table"
  while IFS=$'\t' read -r k m n mi di path; do
    [[ $k == closure && $mi == "$id" && $di != "$id" && $members == *" $di "* && $allowed != *" $di "* && " $bad" != *" $n "* ]] && bad+="$n "
  done <<<"$table"
  if [[ -n $bad ]]; then
    printf 'EDGE    %-22s links %s— %s\n' "$pkg" "$bad" "$why"
    for n in $bad; do printf '          %s\n' "$(path_to "$pkg" "$n")"; done
    fail=1; edge_bad=1
  fi
}
linked_only_by() {  # linked_only_by <name> <packages> <dev: a member, any or none> <why>: every normal or build edge to it is one of the packages', each links it, every dev edge the dev member's
  local name=$1 pkgs=$2 dev=$3 why=$4 dep kind who wid bad='' linked=' ' pkg pid ours did=''
  for pkg in $pkgs; do
    pid=$(member_id "$pkg") || true; [[ -z $pid ]] || named "$pkg"   # a member by its id; a crate outside, by its name
  done
  case $dev in any | none) ;; *) named "$dev"; did=$(member_id "$dev") ;; esac
  while IFS=$'\t' read -r dep kind who wid; do
    [[ $dep == "$name" ]] || continue
    if [[ $kind == dev ]]; then
      [[ $dev == any || $wid == "$did" ]] || bad+="$who (dev, $wid) "
    else
      ours=''
      for pkg in $pkgs; do
        pid=$(member_id "$pkg") || true
        [[ $wid == "$pid" || ( -z $pid && $who == "$pkg" ) ]] && { ours=1; linked+="$pkg "; }
      done
      [[ -n $ours ]] || bad+="$who ($kind, $wid) "
    fi
  done <<<"$sole_dependents"
  for pkg in $pkgs; do
    if [[ $linked != *" $pkg "* ]]; then
      printf 'EDGE    %-22s is linked by no %s in a normal edge — the graph was not read, or it left its crate (%s)\n' "$name" "$pkg" "$why"
      fail=1; edge_bad=1
    fi
  done
  if [[ -n $bad ]]; then
    printf 'EDGE    %-22s is linked by %s— %s\n' "$name" "$bad" "$why"
    fail=1; edge_bad=1
  fi
}
tls_is() {  # tls_is <why> <line>...: the graph's reqwest and rustls lines are exactly these
  local why=$1 want
  shift
  want=$(printf '%s\n' "$@")
  if [[ $tls_stack != "$want" ]]; then
    printf 'EDGE    %-22s is not the one the Rust daemon has presented — %s\n' 'the TLS stack' "$why"
    printf '          named:  %s\n' "$@"
    while IFS= read -r want; do printf '          graph:  %s\n' "$want"; done <<<"$tls_stack"
    fail=1; edge_bad=1
  fi
}
# The frontends are named here; a new one is added to the daemon's list
# when its package exists — the reverse direction, that nothing links the
# daemon, needs no list.
forbid acquisition-daemon 'the daemon links protocol and store, never the client crate, the planner, the search, a frontend or the frontends'"'"' listener (C1, C39, C89, C207)' \
  acquisition-client acquisition-plan acquisition-search acquisition-cli acquisition-mcp acquisition-desktop acquisition-loopback
only_self acquisition-daemon 'no package but acquisition-daemon names the daemon — a frontend is never in-process with it, and the client never embeds it (C1, C13, C82)'
forbid acquisition-client 'the client links protocol, store and tokio, never the daemon or the planner (C1, §2.1)' \
  acquisition-daemon acquisition-plan
forbid acquisition-plan  'the planner links protocol and store, never the daemon, the client, the search, an HTTP client or an async runtime (C15, C39, C89, §2.1)' \
  acquisition-daemon acquisition-client acquisition-search reqwest tokio
forbid acquisition-search 'the search links the store, and the planner once a query reads the effective price — never the daemon, the client, a frontend, the frontends'"'"' listener, an HTTP client or an async runtime (C89, C207)' \
  acquisition-daemon acquisition-client acquisition-cli acquisition-mcp acquisition-desktop acquisition-loopback reqwest tokio
forbid acquisition-store 'the store links no daemon, no client, no protocol, no planner, no search and no HTTP client (C41, C89; the split, §2.1)' \
  acquisition-daemon acquisition-client acquisition-protocol acquisition-plan acquisition-search reqwest tokio
allow acquisition-protocol normal serde serde_json
# C207, C1: the guard of a listener a page is served on is one crate,
# below every crate of this workspace and linked by the frontends that
# serve a page, never by the shared layer, which acq-mcp links.
no_member acquisition-loopback 'the listener'"'"'s crate links no workspace crate: a frontend hands it its routes (C1, C207)'
only_self acquisition-loopback 'no package but acquisition-cli and acquisition-desktop links the listener'"'"'s crate: only a frontend that serves a page takes a web server (C1, C207)' acquisition-cli acquisition-desktop
# C208: a resident window's rules are a crate that links the search and
# the store alone, so its documents are a function of an ask, a store and
# a time: it can serve nothing (no listener, no HTTP), send nothing (no
# client, no verbs, which link the client), and wait on nothing (no
# runtime). The desktop program is the one frontend that links it.
forbid acquisition-window 'a window'"'"'s rules link the search and the store alone: never a runtime, a listener, an HTTP crate, the client, the verbs or a frontend (C208)' \
  acquisition-daemon acquisition-client acquisition-verbs acquisition-cli acquisition-mcp acquisition-desktop acquisition-loopback acquisition-transport reqwest tokio axum hyper
only_self acquisition-window 'no package links the crate of a window'"'"'s rules but the desktop program (C202, C208)' acquisition-desktop
# The table of dependencies one crate alone links (`sole_links`, above).
# C161, C1: the one HTTP client lives in the transport crate, which links
# no workspace crate and is linked by the daemon alone, so reqwest enters
# the production graph through it alone; the daemon's tests that drive a
# real socket take reqwest as the one dev edge.
for row in "${sole_links[@]}"; do
  IFS=$'\t' read -r sole_name sole_pkgs sole_dev sole_why <<<"$row"
  linked_only_by "$sole_name" "$sole_pkgs" "$sole_dev" "$sole_why"
done
no_member acquisition-transport 'the transport crate links no workspace crate: the daemon gives it the user-agent and the timeouts (C1, C161)'
only_self acquisition-transport 'no package but acquisition-daemon links the transport crate, whose one caller is the choke point (C1, C161)' acquisition-daemon
# C1, C15: the limiter's arithmetic and the header grammar are a crate
# with no I/O, so what a limiter answers is a function of the values and
# the instants its caller gives it. It can send and serve nothing (no HTTP
# crate), wait on nothing (no runtime) and reach no other state (no member
# but the protocol crate, whose status types its views build). The daemon
# alone links it, so its one caller is the choke point's lock.
no_member acquisition-pacing 'the pacing crate links the protocol crate alone, and no other workspace crate (C1)' acquisition-protocol
forbid acquisition-pacing 'the pacing crate links no runtime and no HTTP crate (C1, C15)' reqwest tokio axum hyper
only_self acquisition-pacing 'no package but acquisition-daemon links the pacing crate: the limiter is called under the choke point'"'"'s lock alone (C1)' acquisition-daemon
http_only_through() {  # http_only_through <why>: no member reaches an HTTP client but through the transport crate
  local why=$1 kind m n path read=0 members=0 k mi di bad=''
  while IFS=$'\t' read -r k _ _ mi di _; do [[ $k == closure && $mi == "$di" ]] && members=$((members + 1)); done <<<"$table"
  while IFS=$'\t' read -r kind m n path; do
    case $kind in
      read)  read=$((read + 1)) ;;
      '')    ;;
      reach) bad+="          $path"$'\n'
             printf 'EDGE    %-22s reaches %s outside the transport crate — %s\n' "$m" "$n" "$why" ;;
      *)     printf 'EDGE    the HTTP client reader answered "%s" — the graph was not read\n' "$kind"; fail=1; edge_bad=1; return ;;
    esac
  done <<<"$http_reach"
  [[ -n $bad ]] && { printf '%s' "$bad"; fail=1; edge_bad=1; }
  if ((read != members - 1)); then
    printf 'EDGE    the HTTP client reader walked %d members of %d but the transport — the graph was not read\n' "$read" "$members"
    fail=1; edge_bad=1
  fi
}
http_only_through 'an HTTP client reached by any other road is a second path to GGG that no gate counts: send through the choke point, whose transport is the one client (invariant 1, C161)'
# C169: the stack every send of the Rust daemon has been carried by (N52).
# A patch release moves no line; a new release line, another backend,
# provider, root store or source, `http2`, or a declared line that is not
# the other's does, and is ruled before it is named here.
tls_is 'a change of TLS backend, crypto provider, root store, offered protocol, source or release line is the owner'"'"'s ruling, then a live run, never a dependency bump (C169, N52)' \
  'declared acquisition-daemon dev ^0.12 no-default-features json,rustls-tls' \
  'declared acquisition-transport normal ^0.12 no-default-features json,rustls-tls' \
  'resolved reqwest 0.12 crates.io json,rustls-tls,rustls-tls-webpki-roots,rustls-tls-webpki-roots-no-provider' \
  'resolved ring 0.17 crates.io -' \
  'resolved rustls 0.23 crates.io ring,std,tls12' \
  'resolved webpki-roots 1.0 crates.io -'
# What no manifest decides: a TLS option on
# a client builder, and the process's default crypto provider, which
# reqwest takes before its own ring. Neither is named, outside a comment
# line, by the transport's source or the daemon's, tests included: the
# one client is built with a user-agent and a redirect policy alone. A
# spelling grep, as the door grep below is (#196).
tls_words='install_default|CryptoProvider|_tls_version|tls_sni|tls_info|tls_built_in|add_root_certificate|add_crl|use_preconfigured_tls|use_rustls_tls|use_native_tls|danger_accept_invalid|\.identity\(|http2_|http3_|https_only'
if tls_hits=$(grep -rnE "$tls_words" crates/acquisition-transport/src crates/acquisition-daemon/src | grep -vE '^[^:]+:[0-9]+:[[:space:]]*//'); then
  printf 'EDGE    %-22s is set in source — a TLS option on a client or a crypto provider installed in the daemon changes what the Rust daemon presents, and is the owner'"'"'s ruling first (C169)\n' 'the TLS stack'
  while IFS= read -r line; do printf '          %s\n' "${line:0:160}"; done <<<"$tls_hits"
  fail=1; edge_bad=1
fi
allow acquisition-protocol dev    serde serde_json
allow acquisition-protocol build  sha2
if grep -rqE 'Annotations|annotations_path' crates/acquisition-daemon/src crates/acquisition-protocol/src crates/acquisition-client/src; then
  echo 'EDGE    crates/acquisition-{daemon,protocol,client}/src    names the intent API — the daemon, the wire and the client are permanently blind to intent (C34)'
  fail=1; edge_bad=1
fi
# The doors into semantics only the verbs crate opens (C46, every
# frontend an adapter; C1): an index loaded, a facts or intent
# file opened, a plan compiled, read back from its JSON or gated, an
# apply's parameters built, a quote asked, the ledger read, the use
# door — named by no frontend's
# source, so a frontend that answers for itself is refused here, not
# found by a review. `Client::observe` is not a door: `auth status` and
# `daemon stop` observe with no semantics to move.
# The grep reads every file under the source trees it names, the web UI's
# module (`acquisition-cli/src/web`, C139) among them.
# A door is named by its type and `::open`, so every opener of a facts,
# intent or user file is one, the read-only ones among them (#404: the
# pattern named `open_for` and missed `open_read_only_for` and
# `open_read_only_at`). The crate of a window's rules is read with the
# frontends: it is handed its handles and opens none (C208).
# The facts' writer is named whole (C193, a frontend reads the facts
# through a type that cannot write them): the reader a frontend is handed
# has no method that alters the file, so a frontend alters one only by
# naming the writer, and its name anywhere in a frontend's source, a
# comment's among them, is refused. A write of the facts a frontend needs
# is asked of the verbs' writing door. A plan read back from its JSON is
# the verbs' one reader's (`refresh::read_plan`), which takes the plan
# document or its envelope alone, so no door reads one form the others
# refuse.
doors='Index::load|Store::open|FactsWriter|Annotations::open|User::open|plan_refresh|RefreshPlan::from_value|check_spendable|apply_params_of|\.quote\(|Persisted::observe|Client::connect'
if grep -rqE "$doors" crates/acquisition-cli/src crates/acquisition-mcp/src crates/acquisition-desktop/src crates/acquisition-window/src; then
  echo 'EDGE    crates/acquisition-{cli,mcp,desktop,window}/src    opens a door only the verbs crate opens — an index, a store, a plan, a quote, the ledger or the use door is the shared layer'"'"'s (C46)'
  fail=1; edge_bad=1
fi
# C207, one guard: a frontend serves a page only through the listener's
# crate, whose socket stays its own and whose routes stand behind its
# guard. So no frontend's source binds a socket that listens or serves
# one itself (#404): a spelling grep, as the door grep above is, comment
# lines aside. axum, which a frontend links to write its routes, is let
# through; its `serve` is not.
listen_words='TcpListener|UnixListener|UdpSocket|NamedPipeServer|axum::serve|hyper::server|hyper_util::server|into_make_service'
if listen_hits=$(grep -rnE "$listen_words" crates/acquisition-cli/src crates/acquisition-mcp/src crates/acquisition-desktop/src crates/acquisition-window/src | grep -vE '^[^:]+:[0-9]+:[[:space:]]*//'); then
  echo 'EDGE    crates/acquisition-{cli,mcp,desktop,window}/src    binds or serves a listener of its own — a page is served through the listener'"'"'s crate alone, behind its one guard (C207)'
  while IFS= read -r line; do printf '          %s\n' "${line:0:160}"; done <<<"$listen_hits"
  fail=1; edge_bad=1
fi
# C208: a window's rules read no clock. The time of an ask is an argument
# the program gives, so a document is the same for the same ask, store and
# time, and nothing kept between asks can hold a word of the time it was
# made at. A spelling grep over the crate's sources, comment lines aside.
if clock_hits=$(grep -rnE 'store::now|check_now|SystemTime|Instant::now' crates/acquisition-window/src | grep -vE '^[^:]+:[0-9]+:[[:space:]]*//'); then
  echo 'EDGE    crates/acquisition-window/src    reads a clock — a window'"'"'s rules take the time of an ask as an argument (C208)'
  while IFS= read -r line; do printf '          %s\n' "${line:0:160}"; done <<<"$clock_hits"
  fail=1; edge_bad=1
fi
if ((edge_bad == 0)); then
  echo 'ok      dependencies  daemon ∌ client/planner/search/frontend, nothing ∌ daemon but itself, client ∌ daemon/planner, planner ∌ daemon/client/search/HTTP/async, search ∌ daemon/client/frontend/HTTP/async, store ∌ daemon/client/protocol/search/HTTP, daemon/protocol/client ∌ intent API, frontends ∌ the layer'"'"'s doors, protocol = serde only, reqwest only through transport, rusqlite only through the store, libsqlite3-sys only through rusqlite, keyring only through the daemon, mimalloc only through the programs that hold a corpus, no HTTP client but through transport, transport ∌ members, nothing ∌ transport but the daemon, pacing ∌ runtime/HTTP/members but the protocol, nothing ∌ pacing but the daemon, the TLS stack as named, loopback ∌ members, nothing ∌ loopback but the CLI and the desktop, daemon/search ∌ loopback, window ∌ runtime/listener/HTTP/client/verbs/frontend, nothing ∌ window but the desktop, window ∌ doors/clock, frontends ∌ a listener of their own (C1, C15, C34, C39, C41, C46, C48, C89, C161, C169, C207, C208, §2.1, invariant 5)'
fi

# ---- 7. a group's meaning has one reader ---------------------------------
# What `line( … )` means — what it selects, which sources it admits, its
# together bound, whether its selector asks a flag, its template tests — is
# computed once, when the query is bound, in acquisition-search's `group`
# module, and read from there. The fault this holds off is a meaning read
# again off the syntax by the function that needs it next, which
# parentheses then change (invariant 7 of the surface, `SEARCH-SLICE.md`
# at `b6197a82`). P5: a rule that can
# be broken silently becomes structure. So no source file of any crate
# names a group's tree, authored (`Member`) or bound (`BMember`), but the
# modules that build, print and validate it, and that one — names, and not
# only matches on, so that an alias is no way round; the crate's re-export
# is the one line let through, for a caller that builds a tree.
group_modules='^crates/acquisition-search/src/(tree|parse|print|json|template|group)\.rs:'
group_readers=$(grep -rnE '(^|[^A-Za-z0-9_])B?Member([^A-Za-z0-9_]|$)' crates/*/src --include='*.rs' \
  | grep -vE "$group_modules" | grep -vE '^crates/acquisition-search/src/lib\.rs:[0-9]+:pub use tree::\{' || true)
if [[ -n $group_readers ]]; then
  echo "GROUP   a group's tree is named outside the modules that build, print and validate it and the one that computes its meaning (acquisition-search: tree, parse, print, json, template, group) — a fact of a group is added to group.rs and read from there:"
  printf '%s\n' "$group_readers" | cut -c1-160 | sed 's/^/          /'
  fail=1
elif [[ ! -f crates/acquisition-search/src/group.rs ]]; then
  echo "GROUP   crates/acquisition-search/src/group.rs is gone: the rule names a module that does not exist"
  fail=1
else
  printf 'ok      %-13s a group'"'"'s tree is named by tree, parse, print, json, template and group alone (step 4b)\n' group
fi


# ---- 8. the test layout ------------------------------------------------------
# A crate's integration tests are one binary (C122): `tests/main.rs` lists
# every other file as a module, so the shared modules and the crate's own
# dependencies link once. A file that sets the process environment (a
# `session(`, the harness's one lock and isolation list applied to the
# test's own process, or a `set_var(` or `remove_var(` of its own, as the
# daemon's knobs test, which has no harness, does) is its own binary,
# since a process-wide write leaks
# into every test beside it under `cargo test`. Read as files:
# the roots are the files no other file under `tests/` lists as a module;
# at most one root sets nothing, and it lists none that does. A
# file a manifest does not discover and no root lists is a second plain
# root, refused alike. Then held to the manifest, read with tomllib:
# where it sets `autotests = false` its `[[test]]` paths are the roots
# exactly, each named once, so an entry deleted, which drops a binary
# silently, is refused, an entry naming no root too, and a root two
# entries name, whose suite would run twice; where discovery is on every
# file is its own binary, so a root that lists the others as modules
# would run each of them twice, and is refused.
if ! layout=$(python3 -I - <<'PY'
import glob, os, re, sys, tomllib
MOD = re.compile(r"(?m)^\s*(?:pub\s+)?mod\s+([A-Za-z_][A-Za-z0-9_]*)\s*;")
SETS = re.compile(r"(?<![\w])(?:session|set_var|remove_var)\(")
bad = []; n = 0
for tests in sorted(glob.glob("crates/*/tests")):
    text = {os.path.basename(f)[:-3]: open(f, encoding="utf-8").read() for f in sorted(glob.glob(tests + "/*.rs"))}
    if not text:
        continue
    n += 1
    listed = {m for t in text.values() for m in MOD.findall(t)}
    roots = [stem for stem in text if stem not in listed]
    plain = [stem for stem in roots if not SETS.search(text[stem])]
    if len(plain) > 1:
        bad.append(f"LAYOUT  {tests}: {len(plain)} files set no process environment (no session(, set_var( or remove_var() ({', '.join(plain)}) — one is the crate's binary of modules, and the rest are modules of it or binaries that set the process environment (C122)")
    for root in plain:
        for m in MOD.findall(text[root]):
            if m in text and SETS.search(text[m]):
                bad.append(f"LAYOUT  {tests}/{root}.rs lists {m} as a module, and {m}.rs sets the process environment — a file that sets the process environment is its own binary (C122)")
    crate = os.path.dirname(tests)
    with open(os.path.join(crate, "Cargo.toml"), "rb") as f:
        manifest = tomllib.load(f)
    rooted = {f"tests/{stem}.rs" for stem in roots}
    if manifest.get("package", {}).get("autotests", True) is False:
        paths = [os.path.normpath(t.get("path", f"tests/{t['name']}.rs")) for t in manifest.get("test", [])]
        for path in sorted({p for p in paths if paths.count(p) > 1}):
            bad.append(f"LAYOUT  {crate}/Cargo.toml names {path} in {paths.count(path)} [[test]] entries: Cargo builds and runs that suite once per entry (C122)")
        declared = set(paths)
        for path in sorted(rooted - declared):
            bad.append(f"LAYOUT  {crate}/{path} is a test binary's root and its manifest, which turns discovery off, names it in no [[test]] entry: its tests never run (C122)")
        for path in sorted(declared - rooted):
            bad.append(f"LAYOUT  {crate}/Cargo.toml names {path} in a [[test]] entry, and it is no root under tests/: a module of another binary, or no file (C122)")
    elif listed & set(text):
        bad.append(f"LAYOUT  {crate}/Cargo.toml leaves test discovery on while a file under tests/ lists the others as modules: every file is then its own binary as well, and runs twice — set autotests = false and name the binaries (C122)")
print("\n".join(bad) if bad else f"ok      {'layout':<13} {n} crates' tests: one binary of modules each, the files that set the process environment their own (C122)")
sys.exit(1 if bad else 0)
PY
); then fail=1; fi
printf '%s\n' "$layout"


# ---- 9. a test spawns a workspace binary through the harness ------------
# Every test process takes the harness's one isolation list (C122): a
# child started with a hand-written environment inherits whatever the
# shell exports, an `ACQ_*` knob or the owner's store among them (a
# printed command run through `sh`, or `acq-mcp` started bare). So under a
# crate's `tests/`, outside its `harness/` directory,
# no file names `CARGO_BIN_EXE_` — a test reaches its binary through the
# harness's `acq_exe` or `exe` and spawns it through a harness function,
# each of which applies the list — and every `Command::new(` names a
# system tool on the allowlist below, by its bare literal: never a path or
# a binary's name, which a literal can carry as well as a variable, and
# never a shell. A new tool is added to the list by name. Comment
# lines are not read. The daemon crate's `tests/` is excepted by name: it
# cannot link the harness, which links the client (check 5), and starts
# `acqd` from an emptied environment.
if ! spawns=$(python3 -I - <<'PY'
import glob, re, sys
SPAWN = re.compile(r'Command::new\(\s*([^)]*)\)?')
TOOLS = {'"kill"', '"ps"'}
bad = []; n = 0
for path in sorted(glob.glob("crates/*/tests/**/*.rs", recursive=True)):
    if "/harness/" in path or path.startswith("crates/acquisition-daemon/"):
        continue
    n += 1
    lines = open(path, encoding="utf-8").read().splitlines()
    text = "\n".join("" if l.lstrip().startswith("//") else l for l in lines)
    for m in re.finditer(r"CARGO_BIN_EXE_", text):
        at = text.count("\n", 0, m.start()) + 1
        bad.append(f"SPAWN   {path}:{at} names CARGO_BIN_EXE_ outside the harness: a test reaches its binary through the harness (acq_exe, exe) and spawns it through a harness function, which applies the one isolation list (C122)")
    for m in SPAWN.finditer(text):
        arg = m.group(1).strip()
        if arg in TOOLS:
            continue
        at = text.count("\n", 0, m.start()) + 1
        what = "through a shell" if arg == '"sh"' else f"{arg[:40]}, which is not an allowed system tool (kill, ps)"
        bad.append(f"SPAWN   {path}:{at} spawns {what} outside the harness: a workspace binary is spawned by a harness function, which applies the one isolation list, and a printed command runs through the harness's printed (C122)")
print("\n".join(bad) if bad else f"ok      {'spawns':<13} {n} test files outside the harness name no binary and spawn only an allowed system tool: every workspace binary a test starts takes the one isolation list (C122)")
sys.exit(1 if bad else 0)
PY
); then fail=1; fi
printf '%s\n' "$spawns"


# ---- 10. every blocking task the daemon spawns is counted ---------------
# A door scenario's park hook (C158) moves virtual time only when nothing
# the scenario started can run: no send in flight (the transports' holds)
# and no blocking task in flight, the count `Daemon::blocking` keeps from
# before its spawn until a runtime task has observed its completion. A `spawn_blocking` written
# anywhere else in the daemon runs uncounted, the runtime parks beside
# it, and time moves under it: a scenario that was deterministic stops
# being so, silently. So under `crates/acquisition-daemon/src`, outside
# its `tests/` directories (whose tests may spawn their own), the word
# appears on one non-comment line, inside `fn blocking`. Comment lines
# are not read.
if ! blocking=$(python3 -I - <<'PY'
import glob, re, sys
HELPER = "crates/acquisition-daemon/src/daemon.rs"
sites = []; n = 0; span = None
for path in sorted(glob.glob("crates/acquisition-daemon/src/**/*.rs", recursive=True)):
    if "/tests/" in path:
        continue
    n += 1
    lines = open(path, encoding="utf-8").read().splitlines()
    code = ["" if l.lstrip().startswith("//") else l for l in lines]
    for at, line in enumerate(code, 1):
        if "spawn_blocking" in line:
            sites.append((path, at))
    if path == HELPER:
        # The helper's body: from its `fn blocking` to the brace closing it.
        for at, line in enumerate(code, 1):
            if re.match(r"\s*(?:pub(?:\([^)]*\))?\s+)?fn blocking\b", line):
                depth = 0; opened = False
                for end, body in enumerate(code[at - 1:], at):
                    depth += body.count("{") - body.count("}")
                    opened = opened or "{" in body
                    if opened and depth == 0:
                        span = (at, end)
                        break
                break
inside = [s for s in sites if span and s[0] == HELPER and span[0] <= s[1] <= span[1]]
bad = [f"BLOCKING {path}:{at} spawns a blocking task outside Daemon::blocking: the door's park hook cannot count it, and virtual time would move under it; spawn it through Daemon::blocking (C158)" for path, at in sites if (path, at) not in inside]
if span is None:
    bad.append(f"BLOCKING {HELPER} has no fn blocking, the helper that counts every blocking task (C158)")
elif len(inside) != 1:
    bad.append(f"BLOCKING {HELPER}:{span[0]} fn blocking writes spawn_blocking {len(inside)} times, where the helper is the one site (C158)")
if bad:
    print("\n".join(bad))
    sys.exit(1)
path, at = inside[0]
print(f"ok      {'blocking':<13} {n} daemon source files outside tests/: the one spawn_blocking is {path}:{at}, in Daemon::blocking, which counts it for the door's park hook (C158)")
PY
); then fail=1; fi
printf '%s\n' "$blocking"

# ---- 11. the routes whose first send carries no probe, held in one set ----
# C159: the routes whose first send in a lifetime carries no probe are the
# daemon's declaration (`NO_HEAD_ROUTES`, `daemon/routes.rs`) and the
# token endpoint (`TOKEN_ROUTE`, the pacing crate's `limiter.rs`); the daemon
# harness's wire oracle reads the two constants. Two copies of the set
# live where the daemon crate cannot be linked or read: the client
# harness's journal oracle (a `matches!` of the route names), and the
# live-run verifier's `NO_PROBE` (Python). Each copy's set is read
# whole and held equal to the set the two constants compose: a Python
# copy through `ast.literal_eval` of its whole right-hand side, every
# member a string; a Rust literal (the declaration's array, the client's
# `matches!` from its paren to the one closing it) element by element,
# each a plain string literal. A copy or a constant not found once, or
# holding a member the reader cannot name, fails, never passes as the
# part of the set it could read.
if ! exempt=$(python3 -I - <<'PY'
import ast, re, sys
# Each set is read whole, never a shape of it (REVIEW-CHECKLIST.md, "A
# reader whose partial answer satisfies every rule"): a Python copy is
# the value `ast.literal_eval` makes of its whole right-hand side, a set
# of strings and nothing else; a Rust literal is every element between
# its delimiters, each required to be a plain string literal, so a
# member the reader cannot name refuses rather than drops out.
bad = []
def read(path):
    return open(path, encoding="utf-8").read()
def refuse(path, what, why):
    bad.append(f"EXEMPT  {path}: {what} {why}, so the copy cannot be compared whole and is refused (C159)")
    return None
def once(path, pattern, what):
    found = re.findall(pattern, read(path), re.S | re.M)
    if len(found) != 1:
        bad.append(f"EXEMPT  {path} holds {what} {len(found)} times, where the check reads it once: the copy cannot be compared, so it is refused (C159)")
        return None
    return found[0]
RUST_STR = re.compile(r'\s*"([^"\\]*)"\s*')
def rust_strings(path, what, text, sep):
    # Every element between the delimiters, a trailing separator allowed.
    parts = text.split(sep)
    if parts and not parts[-1].strip():
        parts = parts[:-1]
    out = []
    for part in parts:
        m = RUST_STR.fullmatch(part)
        if not m:
            return refuse(path, what, f"has the element {part.strip()[:40]!r}, which is not a plain string literal")
        out.append(m[1])
    if not out:
        return refuse(path, what, "has no element")
    if len(set(out)) != len(out):
        return refuse(path, what, f"names a route twice ({out})")
    return set(out)
def matches_body(path, text, anchor, what):
    # From `matches!(` to its closing paren, by depth, then the pattern:
    # what follows the first top-level comma.
    at = text.find(anchor)
    if at < 0 or text.find(anchor, at + 1) >= 0:
        bad.append(f"EXEMPT  {path} holds {what} {0 if at < 0 else 'more than one'} times, where the check reads it once: the copy cannot be compared, so it is refused (C159)")
        return None
    start = at + len(anchor)
    depth, i, comma = 1, start, None
    while i < len(text) and depth:
        c = text[i]
        if c == '"':
            i = text.index('"', i + 1)
        elif c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
        elif c == "," and depth == 1 and comma is None:
            comma = i
        i += 1
    if depth or comma is None:
        return refuse(path, what, "has no closed matches!(subject, pattern)")
    return text[comma + 1 : i - 1]
def python_set(path, what):
    rhs = once(path, r"^NO_PROBE = ([^\n]*)$", what)
    if rhs is None:
        return None
    try:
        value = ast.literal_eval(rhs)
    except (ValueError, SyntaxError) as e:
        return refuse(path, what, f"is {rhs[:60]!r}, which is no literal ({type(e).__name__})")
    if not isinstance(value, (set, frozenset)):
        return refuse(path, what, f"is a {type(value).__name__}, not a set")
    strange = [m for m in value if not isinstance(m, str)]
    if strange:
        return refuse(path, what, f"has the member {strange[0]!r}, which is not a string")
    return set(value)
ROUTES = "crates/acquisition-daemon/src/daemon/routes.rs"
LIMITER = "crates/acquisition-pacing/src/limiter.rs"
CLIENT = "crates/acquisition-client/tests/harness/mod.rs"
declared = once(ROUTES, r"const NO_HEAD_ROUTES: &'static \[&'static str\] = &\[([^\]]*)\];", "NO_HEAD_ROUTES")
token = once(LIMITER, r'^pub const TOKEN_ROUTE: &str = "([^"\\]*)";', "TOKEN_ROUTE")
declared = None if declared is None else rust_strings(ROUTES, "NO_HEAD_ROUTES", declared, ",")
if declared is None or token is None:
    print("\n".join(bad)); sys.exit(1)
daemon = declared | {token}
what = "the journal oracle's matches! of the routes it does not probe"
body = matches_body(CLIENT, read(CLIENT), "let probed = !matches!(", what)
copies = [
    (CLIENT, what, None if body is None else rust_strings(CLIENT, what, body, "|")),
    ("tools/tracer-verify.py", "NO_PROBE", python_set("tools/tracer-verify.py", "NO_PROBE")),
]
for path, what, copy in copies:
    if copy is not None and copy != daemon:
        bad.append(f"EXEMPT  {path}: {what} is {sorted(copy)}, the daemon's set is {sorted(daemon)} (NO_HEAD_ROUTES with TOKEN_ROUTE): a copy of the routes whose first send carries no probe holds the daemon's set (C159)")
if bad:
    print("\n".join(bad)); sys.exit(1)
print(f"ok      {'exempt':<13} {len(copies)} copies of the routes whose first send carries no probe, each read whole, equal the daemon's {sorted(daemon)}, NO_HEAD_ROUTES with TOKEN_ROUTE (C159)")
PY
); then fail=1; fi
printf '%s\n' "$exempt"

# ---- the tail test module: check 12's reader ---------------------------
# A file's tail test module, as check 12 exempts it: a line
# `#[cfg(test)]` at column zero whose next line is `mod <ident> {` at
# column zero, closed by the first later line that is exactly `}`, which
# must be the file's last non-blank line. No brace is counted for the
# module, so a brace in a string cannot move its end; a file where that
# line is not the last, or where two such modules open, is refused as
# unrecognised. Printed as Python source, which check 12's reader runs
# before its own.
tail_reader() {
  cat <<'PY'
import re
def tail_module(path, lines, code, tag, exempts, ruling):
    """The file's tail test module as (first line, last line), or None,
    and a refusal when the file is unrecognised; `code` is `lines` with
    comment lines blanked."""
    opens = [at for at in range(1, len(code)) if code[at - 1] == "#[cfg(test)]" and re.fullmatch(r"mod [A-Za-z_][A-Za-z0-9_]* \{", code[at])]
    if len(opens) > 1:
        return None, f"{tag} {path}:{opens[1]} opens a second #[cfg(test)] module, where the check recognises one tail test module a file: {exempts} it exempts cannot be told apart from production's, so the file is unrecognised; keep one test module at the file's end ({ruling})"
    if not opens:
        return None, None
    start = opens[0]
    close = next((at for at in range(start + 2, len(code) + 1) if code[at - 1] == "}"), None)
    last = max(at for at, line in enumerate(lines, 1) if line.strip())
    if close is None or close != last:
        return None, f"{tag} {path}:{start} opens a #[cfg(test)] module whose closing brace at column zero is not the file's last line: an item after it would pass for a test's, so the file is unrecognised; end the file with its tail test module ({ruling})"
    return (start, close), None
PY
}

# ---- 12. every tokio timer in the daemon sleeps through its clock ------
# C160 (every daemon timer sleeps through its clock; retired, its rule
# and reason at `crates/acquisition-daemon/src/daemon/tests/door.rs`): a
# door scenario's park hook moves virtual time, and fails a door
# wait, by what it accounts for: the daemon's clock's sleepers among
# them. A timer on tokio's own wheel parks beside that clock unseen, so
# the hook would read a park as stuck that a real timer will end. So
# under `crates/acquisition-daemon/src`, outside its `tests/` directories
# and comment lines, tokio's timers are named only inside `impl Clock for
# SystemClock` in `ratelimit.rs` (the span found by brace depth, as
# check 10 finds `fn blocking`'s) and inside a file's tail test module,
# as the reader above recognises it; a file it cannot recognise is
# refused. A `#[cfg(test)]` on any other item exempts nothing.
# Every spelling is read, the import as well as the call: a line naming
# `tokio::time` (a path, `use tokio::time;`, `use tokio::time::{…}`, `use
# tokio::time as …`), a `use tokio::{…}` group whose members name `time`
# (read whole to its `}`), and a bare `time::` path to a timer
# (`time::sleep`, `timeout`, `interval` and their kin), which only such an
# import makes. The tokio crate is never renamed there (no `use tokio as
# …`, no `self as …` in a `use tokio::{…}` group, no `extern crate tokio
# as …`), so with its root unaliased those three readers cover every path
# a timer can take, and the check holds under any spelling.
if ! timers=$(python3 -I -c "$(tail_reader)
$(cat <<'PY'
import glob, re, sys
CLOCK = "crates/acquisition-daemon/src/ratelimit.rs"
WORDS = "sleep through the daemon's Clock, `choke.sleep` or `choke.sleep_until`, removing any import of tokio's timers, or move the test into the file's tail test module (C160)"
TOKIO_TIME = re.compile(r"\btokio::time\b")
GROUP = re.compile(r"\buse\s+(?:::)?tokio::\{")
RENAME = re.compile(r"\b(?:use\s+(?:::)?tokio|extern\s+crate\s+tokio)\s+as\b")
RENAMED = "tokio is never renamed in the daemon's sources, so every timer spells `tokio::time`, which this check reads; import the crate by its name (C160)"
BARE = re.compile(r"(?<![\w:])time::(?:sleep|sleep_until|timeout|timeout_at|interval|interval_at|Sleep|Interval|Timeout)\b")
IMPORT = re.compile(r"\s*(?:pub(?:\([^)]*\))?\s+)?use\b")
bad = []; n = 0; modules = 0; span = None
for path in sorted(glob.glob("crates/acquisition-daemon/src/**/*.rs", recursive=True)):
    if "/tests/" in path:
        continue
    n += 1
    lines = open(path, encoding="utf-8").read().splitlines()
    code = ["" if l.lstrip().startswith("//") else l for l in lines]
    exempt, refusal = tail_module(path, lines, code, "TIMER  ", "the timers", "C160")
    if refusal:
        bad.append(refusal)
        continue
    modules += exempt is not None
    if path == CLOCK:
        for at, line in enumerate(code, 1):
            if re.match(r"impl Clock for SystemClock\b", line):
                depth = 0; opened = False
                for end, body in enumerate(code[at - 1:], at):
                    depth += body.count("{") - body.count("}")
                    opened = opened or "{" in body
                    if opened and depth == 0:
                        span = (at, end)
                        break
                break
    def allowed(at):
        return (exempt and exempt[0] <= at <= exempt[1]) or (path == CLOCK and span and span[0] <= at <= span[1])
    for at, line in enumerate(code, 1):
        if allowed(at):
            continue
        imports = bool(TOKIO_TIME.search(line)) and bool(IMPORT.match(line))
        renamed = bool(RENAME.search(line))
        if GROUP.search(line):
            # The group whole, to its closing brace, its members read for `time`.
            group, depth = "", 0
            for body in code[at - 1:]:
                group += body + "\n"
                depth += body.count("{") - body.count("}")
                if depth <= 0 and "{" in group:
                    break
            members = group[GROUP.search(group).end():]
            imports = imports or bool(re.search(r"(?<![\w:])time\b", members))
            renamed = renamed or bool(re.search(r"(?<![\w:])self\s+as\b", members))
        if renamed:
            bad.append(f"TIMER   {path}:{at} renames the tokio crate: {RENAMED}")
        if imports:
            bad.append(f"TIMER   {path}:{at} imports tokio's timers, which park beside the daemon's clock where the door's park hook cannot see them: {WORDS}")
        elif TOKIO_TIME.search(line) or BARE.search(line):
            bad.append(f"TIMER   {path}:{at} sleeps on tokio's own timer, which parks beside the daemon's clock where the door's park hook cannot see it: {WORDS}")
if span is None:
    bad.append(f"TIMER   {CLOCK} has no impl Clock for SystemClock, the one place a tokio timer stands behind the daemon's clock (C160)")
if bad:
    print("\n".join(bad))
    sys.exit(1)
print(f"ok      {'timers':<13} {n} daemon source files outside tests/: tokio's timers, under any spelling, only in {CLOCK}:{span[0]}-{span[1]}, impl Clock for SystemClock, and {modules} tail test modules (C160)")
PY
)"); then fail=1; fi
printf '%s\n' "$timers"


# ---- 14. one test clock -------------------------------------------------
# Two process runs compared whole flake when they land either side of a
# second and each child ages its times against its own wall clock. So the
# harness fixes one instant per test process and
# passes it on its one isolation list (`ACQ_NOW`), which every child
# reads as now. A time the test stages, or an age it expects, read from
# the wall clock in the test's own code is a second clock beside it. So
# under a crate's `tests/`, in each file that reaches the harness (names
# `harness` in code: the process tests), outside `harness/`, no code line
# names the store's clock (`acquisition_store::now`, `store::now`, or an
# import group that brings in `now`) or `SystemTime::now`. Comment lines
# are not read. A file that reaches no harness is in-process and spawns
# nothing, and the daemon crate's tests cannot link the harness (check 9).
if ! clock=$(python3 -I - <<'PY'
import glob, re, sys
CLOCK = re.compile(r"(?<![\w])(?:acquisition_)?store::now\b|SystemTime::now\b|acquisition_store::\{[^}]*(?<![\w])now\b")
HARNESS = re.compile(r"(?<![\w])harness\b")
bad = []; n = 0
for path in sorted(glob.glob("crates/*/tests/**/*.rs", recursive=True)):
    if "/harness/" in path or path.startswith("crates/acquisition-daemon/"):
        continue
    lines = ["" if l.lstrip().startswith("//") else l for l in open(path, encoding="utf-8").read().splitlines()]
    if not any(HARNESS.search(l) for l in lines):
        continue
    n += 1
    text = "\n".join(lines)
    for m in CLOCK.finditer(text):
        at = text.count("\n", 0, m.start()) + 1
        bad.append(f"CLOCK   {path}:{at} reads the wall clock in a process test: test code reads the harness's now, the one instant every process the test spawns reads as its own, so a time it stages and the age a child says of it are measured against one clock")
print("\n".join(bad) if bad else f"ok      {'test clock':<13} {n} process-test files outside the harness read no wall clock: each takes the harness's one instant, which every child it spawns reads as now")
sys.exit(1 if bad else 0)
PY
); then fail=1; fi
printf '%s\n' "$clock"

# ---- 15. one production transport, built by one choke point -------------
# Invariant 1: every send the daemon makes goes through one choke
# point and its one gate, and the choke point's transport is the one HTTP
# client (C161, check 5). A second `Production` built anywhere is a second
# client whose sends no gate counts; a second production choke point is a
# second gate. Neither is a dependency edge, so the source holds them:
# outside the transport crate, the word `Production` stands on one code
# line of the workspace, inside `fn with_clock_and_rails` in the daemon's
# `ratelimit/choke.rs`; and under `crates/acquisition-daemon/src`, outside
# its `tests/` directories and a file's tail test module (check 12's
# reader), `with_clock_and_rails` is named once besides its definition,
# inside `fn build` in `daemon.rs`, the daemon's builder. Any spelling
# that builds one names the type (an alias is a `use` that names it), and
# a call by any path names the constructor. Comment lines are not read.
# And what the transport crate hands out reaches the choke point's file
# alone: under `crates/acquisition-daemon/src`, by the same reader, the
# word `acquisition_transport` stands on a code line of `ratelimit/choke.rs`
# and of no other file. The daemon has no dependency on reqwest of its
# own, so an item the transport crate exported (a re-export of the client,
# an alias, a function that sends) could be used only by a line that
# names the crate, whatever the export is called and however it is
# spelled there: an import, a rename and a path each write the crate's
# name. So the transport crate's source is not read for what it exports,
# which no reader of spellings can decide. And the choke point's file
# hands the crate's items on to the tests alone: there, a `pub` line that
# names the crate stands directly under `#[cfg(test)]`, so in a production
# build the seam's types are that file's own, and the compiler refuses
# another file that names one, or a function of one, through
# `crate::ratelimit`. What that file itself does with them is not read
# here: a send is made there, and the limiter's spec holds its sends. The crate's name is the one Cargo gives it; a
# dependency renamed in the daemon's manifest is no slip, and is not read.
if ! production=$(python3 -I -c "$(tail_reader)
$(cat <<'PY'
import glob, re, sys
CHOKE = "crates/acquisition-daemon/src/ratelimit/choke.rs"
BUILDER = "crates/acquisition-daemon/src/daemon.rs"
WORD = re.compile(r"(?<![\w])Production(?![\w])")
CTOR = re.compile(r"(?<![\w])with_clock_and_rails(?![\w])")
CRATE = re.compile(r"(?<![\w])acquisition_transport(?![\w])")
DEFN = re.compile(r"\bfn\s+with_clock_and_rails\b")
def span_of(code, head):
    for at, line in enumerate(code, 1):
        if re.match(r"\s*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn " + head + r"\b", line):
            depth = 0; opened = False
            for end, body in enumerate(code[at - 1:], at):
                depth += body.count("{") - body.count("}")
                opened = opened or "{" in body
                if opened and depth == 0:
                    return (at, end)
    return None
bad = []; named = []; called = []; reached = []; n = 0
for path in sorted(glob.glob("crates/**/*.rs", recursive=True)):
    if path.startswith("crates/acquisition-transport/"):
        continue
    n += 1
    lines = open(path, encoding="utf-8").read().splitlines()
    code = ["" if l.lstrip().startswith("//") else l for l in lines]
    for at, line in enumerate(code, 1):
        named += [(path, at)] * len(WORD.findall(line))
    if not path.startswith("crates/acquisition-daemon/src/") or "/tests/" in path:
        continue
    exempt, refusal = tail_module(path, lines, code, "TRANSPORT", "the constructor's calls", "invariant 1")
    if refusal:
        bad.append(refusal)
        continue
    for at, line in enumerate(code, 1):
        if exempt and exempt[0] <= at <= exempt[1]:
            continue
        hits = len(CTOR.findall(line)) - len(DEFN.findall(line))
        called += [(path, at)] * hits
        if path != CHOKE and CRATE.search(line):
            reached.append((path, at))
choke_code = [("" if l.lstrip().startswith("//") else l) for l in open(CHOKE, encoding="utf-8").read().splitlines()]
choke = span_of(choke_code, "with_clock_and_rails")
build = span_of([("" if l.lstrip().startswith("//") else l) for l in open(BUILDER, encoding="utf-8").read().splitlines()], "build")
def within(site, path, span):
    return span is not None and site[0] == path and span[0] <= site[1] <= span[1]
if len(named) != 1 or not within(named[0], CHOKE, choke):
    for path, at in named:
        if not within((path, at), CHOKE, choke):
            bad.append(f"TRANSPORT {path}:{at} names the production transport outside the choke point's constructor: a second one is an HTTP client no gate counts; send through the choke point, which builds the one in ChokePoint::with_clock_and_rails (invariant 1, C161)")
    if len(named) > 1 and all(within(site, CHOKE, choke) for site in named):
        bad.append(f"TRANSPORT {CHOKE}:{named[1][1]} names the production transport {len(named)} times in ChokePoint::with_clock_and_rails, where it is built once (invariant 1, C161)")
    if not named:
        bad.append(f"TRANSPORT {CHOKE} names no production transport: ChokePoint::with_clock_and_rails builds the one, and the check reads it there (invariant 1, C161)")
if len(called) != 1 or not within(called[0], BUILDER, build):
    for path, at in called:
        if not within((path, at), BUILDER, build):
            bad.append(f"TRANSPORT {path}:{at} builds a production choke point outside the daemon's builder: a second choke point is a second gate and a second client; share the daemon's one (invariant 1, C161)")
    if len(called) > 1 and all(within(site, BUILDER, build) for site in called):
        bad.append(f"TRANSPORT {BUILDER}:{called[1][1]} builds the production choke point {len(called)} times in Builder::build, where the daemon builds one (invariant 1, C161)")
    if not called:
        bad.append(f"TRANSPORT {BUILDER} builds no production choke point in fn build: the check reads the one call there (invariant 1, C161)")
for at, line in enumerate(choke_code, 1):
    if CRATE.search(line) and re.match(r"\s*pub\b", line) and (at < 2 or choke_code[at - 2].strip() != "#[cfg(test)]"):
        bad.append(f"TRANSPORT {CHOKE}:{at} re-exports the transport crate's items to the daemon's production source: another file could then reach what that crate hands out without naming it; import them privately, and `pub(crate)` directly under #[cfg(test)] alone, for the tests' transports (invariant 1, C161)")
for path, at in reached:
    bad.append(f"TRANSPORT {path}:{at} names the transport crate outside the choke point's file: what that crate hands out is the choke point's alone, so name the seam's types through crate::ratelimit and send through the choke point (invariant 1, C161)")
if bad:
    print("\n".join(bad))
    sys.exit(1)
print(f"ok      {'transport':<13} {n} workspace source files outside the transport crate: the production transport is named once, {named[0][0]}:{named[0][1]} in ChokePoint::with_clock_and_rails, which the daemon's production source calls once, {called[0][0]}:{called[0][1]} in Builder::build, and that source names the transport crate in {CHOKE} alone, which re-exports it to the tests alone (invariant 1, C161)")
PY
)"); then fail=1; fi
printf '%s\n' "$production"

# ---- 16. an excluded mutant stands where its pattern says ----------------
# C200 (an excluded mutant's line; retired, its reason is this comment).
# `.cargo/mutants.toml` lists the mutants the daemon's tests cannot
# tell apart, each by its line, because the same operator elsewhere in its
# function is caught and must stay tested. An edit above a listed line
# moves it, and the weekly run then reports the mutant as missed, days
# later. So the commit that moves the line meets it here: each pattern is
# read as `<file>.rs:<line>:<col>: <what>$`, its file found
# once among the config's `examine_globs`, and the source at that line and
# column must hold what the pattern replaces or deletes: a binary operator
# whole (`>` is not found in `>=`), a unary one, or a match guard's
# expression whole, to its arm's `=>`, compared with white space left out.
# The check holds nothing it has not read whole. That is the name cargo-mutants gives the mutant (27.1.0, the
# weekly's pin), read from the source and not from the tool, so every
# clone checks it. The function's name is not read: the weekly run still
# holds a pattern that names the right text in the wrong place. A pattern
# in another form (a function replaced, a match arm deleted), or whose
# operator or guard is written as a regular expression and not a literal
# (a bare metacharacter, or an escape that is a class), is one the check
# cannot place, and is refused until the check reads its form.
if ! excluded=$(python3 -I - <<'PY'
import glob, re, sys, tomllib
CONFIG = ".cargo/mutants.toml"
SHAPE = re.compile(r"^(?P<file>(?:[\w-]|\\\.)+):(?P<line>\d+):(?P<col>\d+): (?P<what>.*)\$$")
GUARD = re.compile(r"^replace match guard (?P<x>.+) with \(?(?:true|false)(?:\|(?:true|false))?\)? in .+$")
BINARY = re.compile(r"^replace (?P<x>\S+) with \S+(?: in .+)?$")
UNARY = re.compile(r"^delete (?P<x>\S+)(?: .+)?$")
OPERATOR = re.compile(r"^[-+*/%<>=!&|^]+$")
RUN = re.compile(r"[-+*/%<>=!&|^]+")
def literal(pattern):
    """The text a regular expression matches when it matches one text
    alone: its escapes undone, or None where a metacharacter stands bare
    or an escape is no character's own (`\\s` is a class, not an `s`)."""
    out = []; chars = iter(pattern)
    for c in chars:
        if c == "\\":
            c = next(chars, "")
            if not c or c.isalnum() or c == "_":
                return None
            out.append(c)
        elif c in ".^$*+?()[]{}|":
            return None
        else:
            out.append(c)
    return "".join(out)
config = tomllib.loads(open(CONFIG, encoding="utf-8").read())
examined = sorted({path for g in config.get("examine_globs", []) for path in glob.glob(g)})
bad = []; n = 0
for pattern in config.get("exclude_re", []):
    n += 1
    shape = SHAPE.match(pattern)
    if not shape:
        bad.append(f"MUTANT  {CONFIG}: `{pattern}` is not `<file>.rs:<line>:<col>: <what>$`: an exclusion names its line, so the check can say when the line has moved (C200)")
        continue
    name = literal(shape["file"]); line = int(shape["line"]); col = int(shape["col"])
    what = shape["what"]
    guard = GUARD.match(what); binary = BINARY.match(what); unary = UNARY.match(what)
    if guard:
        x = literal(guard["x"])
    elif binary or unary:
        x = literal((binary or unary)["x"])
        x = x if x is not None and OPERATOR.match(x) else None
    else:
        x = None
    if x is None:
        bad.append(f"MUTANT  {CONFIG}: `{pattern}` replaces or deletes something this check cannot place: it reads an operator or a match guard written as a literal, each character of a regular expression escaped; write it so, or teach check 16 this form (C200)")
        continue
    files = [path for path in examined if path == name or path.endswith("/" + name)]
    if len(files) != 1:
        bad.append(f"MUTANT  {CONFIG}: `{pattern}` names {name}, which {len(files)} of the files `examine_globs` examines are called: the check places an exclusion in one file (C200)")
        continue
    lines = open(files[0], encoding="utf-8").read().splitlines()
    there = "".join(lines[line - 1:line + 8])[col - 1:] if 0 < line <= len(lines) and 0 < col <= len(lines[line - 1]) else ""
    if guard:
        # the whole guard, to its arm's arrow: a guard lengthened is another
        holds = "=>" in there and "".join(there.split("=>", 1)[0].split()) == "".join(x.split())
    elif binary:
        # the whole operator: `>` is not found in `>=`
        holds = RUN.match(there) is not None and RUN.match(there)[0] == x
    else:
        holds = there.startswith(x)
    if not holds:
        bad.append(f"MUTANT  {files[0]}:{line}:{col} no longer holds `{x}`, which `{pattern}` of {CONFIG} excludes there: the line moved or its code changed. Read the exclusion's reason against the code as it stands, then set its line and column (`cargo mutants --list --no-config --file {files[0]}` prints each mutant's), or drop it and pin the mutant (C200)")
print("\n".join(bad) if bad else f"ok      {'excluded mutants':<13} {n} exclusions of {CONFIG} each stand where they say: the source at each line and column begins with the operator or the guard its pattern names")
sys.exit(1 if bad else 0)
PY
); then fail=1; fi
printf '%s\n' "$excluded"

# ---- 17. a facts file is opened by its account's entry ------------------
# C201 (the history in an account's facts is kept state): a facts file
# is never moved, so an account renamed at GGG keeps the file it had,
# and its index entry names it (`AccountEntry::facts_path`). What a
# username gives (`account_path`) is no longer the file an account has,
# so no production source and no example outside the store's index
# module names it: a door that did would open, or create, a second file
# beside the account's history. A test keeps it, any file under a
# `tests/` directory, to name the file a username gives.
facts_named=$(grep -rnE '(^|[^A-Za-z0-9_])account_path([^A-Za-z0-9_]|$)' crates/*/src crates/*/examples --include='*.rs' 2>/dev/null \
  | grep -vE '^crates/acquisition-store/src/index\.rs:' | grep -vE '^crates/[^/]+/(src|examples)/(.*/)?tests/' || true)
if [[ -n $facts_named ]]; then
  echo "FACTS   a facts file is named by its username outside the store's index module — open the file the account's entry names (\`AccountEntry::facts_path\`), which a rename keeps (C201):"
  printf '%s\n' "$facts_named" | cut -c1-160 | sed 's/^/          /'
  fail=1
else
  printf 'ok      %-13s every production source and example opens an account'"'"'s facts file by its entry, never by its username (C201)\n' 'facts files'
fi

# ---- 18. the programs that hold a corpus declare their allocator -------
# C213 (`acq`, `acq-mcp` and the desktop window allocate through
# mimalloc, and the daemon keeps its system's): the attribute once in
# each of their `main.rs` and nowhere else in the crates' sources, and the
# static under each mimalloc's. The dependency rows of check 5 pass with
# a declaration deleted, so the edge alone does not hold the ruling.
ALLOCATORS='crates/acquisition-cli/src/main.rs crates/acquisition-desktop/src/main.rs crates/acquisition-mcp/src/main.rs'
declared=$(grep -rnE '^[[:space:]]*#!?\[global_allocator\]' crates --include='*.rs' 2>/dev/null | LC_ALL=C sort || true)
alloc_bad=''
[[ $(printf '%s\n' "$declared" | cut -d: -f1 | tr '\n' ' ') == "$ALLOCATORS " ]] || alloc_bad=1
for main in $ALLOCATORS; do
  grep -A1 -E '^#\[global_allocator\]$' "$main" | grep -qE '^static [A-Z_]+: mimalloc::MiMalloc = mimalloc::MiMalloc;$' || alloc_bad=1
done
if [[ -n $alloc_bad ]]; then
  echo "ALLOC   \`#[global_allocator]\` stands once in each of $ALLOCATORS, over a static of \`mimalloc::MiMalloc\`, and nowhere else — the programs that hold a corpus allocate through mimalloc and the daemon keeps its system's allocator (C213); it stands at:"
  printf '%s\n' "${declared:-          nowhere}" | cut -c1-160 | sed 's/^\([^ ]\)/          \1/'
  fail=1
else
  printf 'ok      %-13s the three programs that hold a corpus declare an allocator, mimalloc, and no other does (C213)\n' 'allocator'
fi

# ---- 19. a mock world's environment has one definition ------------------
# The names are matched where they are set, however a shell, a Python
# mapping or a skill's prose spells it: a copy kept by hand clears what
# its author thought of, and a knob left in the caller's shell reaches
# the programs it starts.
# What is read as setting a name: the name, a closing quote and bracket if
# it has them, then `=`, `+=`, `:` or `,`, spaces allowed before it. The
# keyring's knob is refused there whatever follows, `=` or nothing too,
# since the daemon reads one set to anything as on; so a comparison is
# refused with it, and none of these files needs one. The provider's is
# refused where `mock` follows. A name built from pieces, or set by a
# command that takes it as a word (`printf -v`, `read`), is not read.
# Left out by path: the definition, its test, this check's own cases, the
# tracer rung's two scripts and the preflight's breakers.
hand_set=$(grep -rnIE \
  "ACQ_(NO_KEYRING[\"']?\]?[[:space:]]*(\+?=|[:,])|PROVIDER[\"']?\]?[[:space:]]*(\+?=|[:,])=?[[:space:]]*[\"']?mock)" \
  tools .claude/skills 2>/dev/null |
  grep -vE '^tools/(mock-world\.json|mock_world_test\.py|arch-check-breakers\.sh|tracer-rung\.sh|tracer-rung-breakers\.sh|preflight-breakers\.sh):' | LC_ALL=C sort || true)
if [[ -n $hand_set ]]; then
  echo "WORLD   a mock world's variables are set by hand; \`tools/mock_world.py\` gives a program or a shell the whole environment, from \`tools/mock-world.json\`:"
  printf '%s\n' "$hand_set" | cut -c1-160 | sed 's/^/          /'
  fail=1
fi
# A generator that fails answers nothing, and `eval` of nothing succeeds.
unread=$(grep -rnIE 'eval[[:space:]]+"?(\$\(|`).*mock_world' tools .claude/skills 2>/dev/null |
  grep -v '^tools/arch-check-breakers\.sh:' | LC_ALL=C sort || true)
if [[ -n $unread ]]; then
  echo "WORLD   a shell evaluates a failed answer of \`tools/mock_world.py env\` as an empty one and goes on; take the lines first (\`lines=\$(…) || exit 1; eval \"\$lines\"\`), or \`run\` the command:"
  printf '%s\n' "$unread" | cut -c1-160 | sed 's/^/          /'
  fail=1
fi
if ! told=$(python3 -I tools/mock_world_test.py 2>&1); then
  echo "WORLD   the mock world's own test fails (\`python3 -I tools/mock_world_test.py\`):"
  grep -v ': ok: ' <<<"$told" | sed 's/^/          /'
  fail=1
elif [[ -z $hand_set$unread ]]; then
  printf 'ok      %-13s one definition of a mock world, and no leftover reaches a program of one (C88, C122)\n' 'mock world'
fi

exit $fail
