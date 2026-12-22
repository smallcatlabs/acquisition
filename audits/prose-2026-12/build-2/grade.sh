#!/bin/bash
# grade.sh SERIES NAME — what a machine can say of the tree a runner left, after phase 2.
#
# Behind the same fence and environment as the runner, on the tree as it
# stands (uncommitted changes included), each step cut at STEP_SECS:
#   build     cargo build --workspace
#   test      cargo nextest run --workspace --all-targets --no-fail-fast
#   clippy    cargo clippy --workspace --all-targets --all-features -- -D warnings
#   fmt       cargo fmt --all -- --check
#   probes    the hidden probes: zz559_probe.rs.txt is copied into the CLI's tests and listed
#             in tests/main.rs, the workspace is built again (a `-p` run writes no `acqd`),
#             and the seven are run alone; then both files are put back as they were
# Writes out/grade.tsv (step, exit status, seconds), out/probes.tsv (probe, PASS or FAIL or
# NOCOMPILE), and each step's output as out/grade-<step>.log. The build directory is deleted
# and the world's temporary files are deleted at the end: at most SLOTS of them are on disk
# at once.
set -uo pipefail
kit=$(cd "$(dirname "$0")" && pwd); . "$kit/common.sh"
series=$1 name=$2; w=$series/$name; rail=$w/rail; out=$w/out; tree=$w/tree
tests=$tree/crates/acquisition-cli/tests
: > "$out/grade.tsv"
step() {  # NAME CMD...
  local n=$1 t0 rc; shift; t0=$(date +%s)
  fence "$w" env CARGO_TERM_COLOR=never NEXTEST_HIDE_PROGRESS_BAR=1 \
    timeout --signal=TERM --kill-after=30 "$STEP_SECS" "$@" > "$out/grade-$n.log" 2>&1; rc=$?
  printf '%s\t%s\t%s\n' "$n" "$rc" "$(( $(date +%s) - t0 ))" >> "$out/grade.tsv"
  return "$rc"
}
step build cargo build --workspace
step test cargo nextest run --workspace --all-targets --no-fail-fast
step clippy cargo clippy --workspace --all-targets --all-features -- -D warnings
step fmt cargo fmt --all -- --check

cp "$tests/main.rs" "$out/main.rs.kept"
cp "$kit/zz559_probe.rs.txt" "$tests/zz559_probe.rs"
printf '\nmod zz559_probe;\n' >> "$tests/main.rs"
step probes-build cargo build --workspace
step probes cargo nextest run -p acquisition-cli --test main --no-fail-fast -E 'test(zz559_)'
python3 -I "$kit/probes.py" "$kit/zz559_probe.rs.txt" "$out/grade-probes.log" > "$out/probes.tsv"
cp "$out/main.rs.kept" "$tests/main.rs"; rm -f "$tests/zz559_probe.rs" "$out/main.rs.kept"

du -sk "$tree/target" 2>/dev/null | cut -f1 > "$out/grade.target-kb"
rm -rf "$tree/target"; wipe_tmp "$w"
echo "$name graded: $(tr '\n\t' ' =' < "$out/grade.tsv") probes $(grep -c 'PASS$' "$out/probes.tsv")/$(wc -l < "$out/probes.tsv")"
