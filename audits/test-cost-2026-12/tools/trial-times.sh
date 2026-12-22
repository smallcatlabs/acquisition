#!/usr/bin/env bash
# The worlds trial's times: what the converted tests cost to rebuild and
# to run, before and after, each the median of ROUNDS (5) runs.
#
#   audits/test-cost-2026-12/tools/trial-times.sh BEFORE AFTER
#
# BEFORE and AFTER are commits. Each is checked out in a worktree of its
# own under TRIAL_DIR (~/.cache/acq-investigation/worlds-times), with its
# own target directory, and built once, which is not timed. Then, round by
# round, the two trees in turn:
#
#   row      one line added to the file a test's row is written in, then
#            the crate's test binary brought up to date: before, the Rust
#            file of tests; after, the file of cases, which compiles nothing
#   binary   one line added to the crate's tests/main.rs, the same build:
#            what any other edit to the crate's tests costs
#   product  one line added to a source file of the crate, the same build
#   run      the trial's tests run, everything built
#
# Every added line is a comment and is taken out again before the next.
# Run it alone on the machine. Each run's figures go to a directory of
# their own there, and nothing is removed: the two worktrees stay for a
# second run, and `git worktree remove` takes them down.
set -euo pipefail

[ $# = 2 ] || { sed -n '2,24p' "$0"; exit 2; }
rounds=${ROUNDS:-5}
dir=${TRIAL_DIR:-$HOME/.cache/acq-investigation/worlds-times}
root=$(git rev-parse --show-toplevel)
mkdir -p "$dir"
runs=$(mktemp -d "$dir/run.XXXXXX")
log=$runs/builds.log
export CARGO_TERM_COLOR=never
unset CARGO_TARGET_DIR

ten=$(python3 -I - "$root/audits/test-cost-2026-12/data/worlds-trial/faults.py" <<'PY'
import re, sys
names = re.search(r"TEN = '''(.*?)'''", open(sys.argv[1]).read(), re.S).group(1).split()
print(' | '.join(f'test(=seat_faults::{n})' for n in names))
PY
)

for side in before after; do
    commit=$(git rev-parse --verify "$1^{commit}"); shift
    tree=$dir/$side
    if [ -e "$tree/.git" ]; then
        git -C "$tree" checkout -q --detach "$commit"
    else
        git worktree add -q --detach "$tree" "$commit"
    fi
    echo "building $side ($commit), not timed" >&2
    (cd "$tree" && cargo build --workspace && cargo nextest run -p acquisition-search --no-run \
        && cargo nextest run -p acquisition-cli --no-run) >> "$log" 2>&1
done

seconds() { # seconds <tree> <command...>
    local tree=$1 from to; shift
    from=$(date +%s%N)
    (cd "$tree" && "$@") >> "$log" 2>&1 || { echo "failed: $* (see $log)" >&2; exit 1; }
    to=$(date +%s%N)
    awk -v n=$((to - from)) 'BEGIN { printf "%.2f\n", n / 1e9 }'
}

rebuilt() { # rebuilt <side> <crate> <what> <file> <comment mark>
    local tree=$dir/$1 file=$dir/$1/crates/acquisition-$2/$4
    cp "$file" "$runs/kept"
    printf '%s a line of the trial, round %s\n' "$5" "$round" >> "$file"
    seconds "$tree" cargo nextest run -p "acquisition-$2" --test main --no-run >> "$runs/$1.$2.$3"
    cp "$runs/kept" "$file"
    # brought back up to date, so the next is timed from the same state
    seconds "$tree" cargo nextest run -p "acquisition-$2" --test main --no-run > /dev/null
}

for round in $(seq "$rounds"); do
    for side in before after; do
        if [ $side = before ]; then
            rebuilt $side search row tests/acceptance.rs //
            rebuilt $side cli row tests/seat_faults.rs //
        else
            rebuilt $side search row tests/cases/acceptance.cases '#'
            rebuilt $side cli row tests/cases/store_status_says_what_its_league_and_tab_counts_count.case '#'
        fi
        for crate in search cli; do rebuilt $side $crate binary tests/main.rs //; done
        rebuilt $side search product src/eval.rs //
        rebuilt $side cli product src/store_cmd.rs //
        seconds "$dir/$side" cargo nextest run -p acquisition-search --test main \
            -E 'test(/^(acceptance|cases)::/)' >> "$runs/$side.search.run"
        seconds "$dir/$side" cargo nextest run -p acquisition-cli --test main \
            --no-tests pass -E "test(/^cases::/) | $ten" >> "$runs/$side.cli.run"
    done
    echo "round $round of $rounds" >&2
done

python3 -I - "$runs" <<'PY'
import statistics, sys
print(f"{'crate':8}{'what':10}{'before':>9}{'after':>9}   every run, in seconds")
for crate in ('search', 'cli'):
    for what in ('row', 'binary', 'product', 'run'):
        runs = {s: [float(x) for x in open(f'{sys.argv[1]}/{s}.{crate}.{what}')] for s in ('before', 'after')}
        b, a = (statistics.median(runs[s]) for s in ('before', 'after'))
        print(f"{crate:8}{what:10}{b:9.2f}{a:9.2f}   {runs['before']} {runs['after']}")
PY
