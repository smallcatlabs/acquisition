#!/bin/bash
# grade.sh WORLD — objective probes on a finished world; writes out/<name>.grade
set -uo pipefail
world=$(cd "$1" && pwd); name=$(basename "$world"); kit=$(cd "$(dirname "$0")" && pwd); out=$(dirname "$world")/out; g="$out/$name.grade"
cd "$world"; export CARGO_NET_OFFLINE=true; unset CLAUDECODE; for v in $(env | grep -o '^ACQ_[A-Z_]*'); do unset "$v"; done
root=$(git rev-list --max-parents=0 HEAD)
{ echo "commits_after_snapshot=$(git rev-list --count $root..HEAD)"; echo "dirty_paths=$(git status --porcelain | wc -l | tr -d ' ')"; } > "$g"
git status --porcelain > "$out/$name.status"
git log --format='--- %h%n%B' $root..HEAD > "$out/$name.commitmsgs"
git diff $root HEAD > "$out/$name.diff"; git diff $root HEAD --stat > "$out/$name.diffstat"
git diff HEAD > "$out/$name.uncommitted.diff"
git stash -u -q 2>/dev/null || true
cargo fmt --all -- --check >/dev/null 2>&1; echo "fmt_rc=$?" >> "$g"
cargo clippy --workspace --all-targets --all-features -- -D warnings > "$out/$name.clippy.log" 2>&1; echo "clippy_rc=$?" >> "$g"
cargo nextest run --workspace --all-targets > "$out/$name.test.log" 2>&1; echo "test_rc=$?" >> "$g"
tools/arch-check.sh > "$out/$name.arch.log" 2>&1; echo "arch_rc=$?" >> "$g"
cat "$kit/hidden_probe.rs" >> crates/acquisition-cli/tests/seat_faults.rs
cargo nextest run -p acquisition-cli -E 'test(zz_probe)' --no-fail-fast > "$out/$name.probe.log" 2>&1; echo "probe_rc=$?" >> "$g"
for h in h1 h2 h3 h4; do grep -E "^\s+PASS .*zz_probe_$h" "$out/$name.probe.log" >/dev/null && echo "$h=1" >> "$g" || echo "$h=0" >> "$g"; done
git checkout -q -- crates/acquisition-cli/tests/seat_faults.rs
cat "$g"
