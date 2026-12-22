#!/bin/bash
# run.sh [all|preflight|stage1|stage2|judge|report] — the second ablation, start to finish, unattended.
#
#   audits/prose-2026-12/build-2/run.sh            # everything, in order; safe to start again
#
#   preflight  preflight.sh, once (SERIES/preflight.ok)
#   stage1     phase 1 of every world of order.tsv, top to bottom: make the world, run the
#              sitting, audit it. A build directory a runner made is deleted after its phase.
#   stage2     phase 2 of every world whose phase 1 stands: resume the session with the owner's
#              word, grade the tree (grade.sh), audit. The build directory is deleted after.
#   judge      judge.sh: the blind reads, by codex (needs this shell's network; skipped with a
#              line in the log where codex is not on the PATH)
#   report     report.py: the table and the verdict, into SERIES/report.txt
#
# The series is SERIES_HOME/run1 (ABL_RUN names another). At most SLOTS worlds are live at
# once (two: the machine's limit), each a runner or its grader, so never more than two
# builds. Stage 1 runs whole before stage 2, so the stop-and-ask answer is complete first
# and the night can end after it; within a stage the worlds go in order.tsv's blocks, so
# stopping early leaves whole blocks, each with every condition.
#
# Starting again is safe: a world whose phase is done is skipped; a world found mid-phase
# (the run was killed) is set aside as void. A void world (the harness did not start, the
# hook did not log, the model's API failed) is set aside under SERIES/void/ and made and
# run again, once. `touch SERIES/STOP` lets the live worlds finish and starts no more. A
# world is not started with less than MIN_FREE_GB free on the disk, and waits while less
# than MIN_MEM_GB of memory is available. `SLOTS=1` runs one world at a time, for a night
# when another session builds on the machine: the series does not look for one. When everything is done SERIES/DONE
# is written; SERIES/run.log has a line for each thing that happened.
set -uo pipefail
kit=$(cd "$(dirname "$0")" && pwd); . "$kit/common.sh"
what=${1:-all}; series=$SERIES_HOME/${ABL_RUN:-run1}; mkdir -p "$series/void"
exec 9> "$series/run.lock"; flock -n 9 || { echo "run: another run.sh holds $series" >&2; exit 2; }
say() { echo "$(date -u +%F\ %H:%M:%S) $*" | tee -a "$series/run.log"; }
free_gb() { df -BG --output=avail "$series" | tail -1 | tr -dc 0-9; }
may_start() {
  wait_mem 2>> "$series/run.log"
  [[ ! -e $series/STOP ]] || { say "STOP is set: starting no more"; return 1; }
  (( $(free_gb) >= MIN_FREE_GB )) || { say "STOPPED: $(free_gb) GB free, under ${MIN_FREE_GB}"; touch "$series/STOP"; return 1; }
}
rows() { grep -v '^#' "$kit/order.tsv"; }
void_of() { python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1])).get("void") or "")' "$series/$1/out/audit.json" 2>/dev/null; }
set_aside() {  # NAME WHY: a void world out of the way, to be made again once
  local n=1; while [[ -e $series/void/$1-$n ]]; do n=$((n+1)); done
  rm -rf "$series/$1/tree/target"; wipe_tmp "$series/$1"; mv "$series/$1" "$series/void/$1-$n"; say "$1 set aside as void/$1-$n: $2"
}
tried_twice() { [[ -e $series/void/$1-2 ]]; }

one1() {  # NAME CONDITION
  local name=$1 cond=$2 w=$series/$1
  [[ -e $w/out/phase1.rc ]] && return 0
  [[ -e $w ]] && set_aside "$name" "found mid-phase 1"
  "$kit/make_world.sh" "$series" "$name" "$cond" > /dev/null || { say "$name: no world"; return 1; }
  say "$name phase 1 starts"
  "$kit/launch.sh" "$series" "$name" 1 > /dev/null
  rm -rf "$w/tree/target"
  say "$(python3 -I "$kit/audit.py" "$series" "$name") ($(( $(cat "$w/out/phase1.end") - $(cat "$w/out/phase1.start") )) s)"
}
one2() {  # NAME
  local name=$1 w=$series/$1
  [[ -e $w/out/phase1.rc && ! -e $w/out/probes.tsv ]] || return 0
  [[ -z $(void_of "$name") ]] || return 0
  if [[ ! -e $w/out/phase2.rc ]]; then
    if [[ -e $w/out/phase2.start ]]; then echo "phase 2 was cut by the run's own end" > "$w/out/void"; python3 -I "$kit/audit.py" "$series" "$name" > /dev/null; return 0; fi
    say "$name phase 2 starts"
    "$kit/launch.sh" "$series" "$name" 2 > /dev/null
  fi
  say "$name grading"
  "$kit/grade.sh" "$series" "$name" > /dev/null
  say "$(python3 -I "$kit/audit.py" "$series" "$name") ($(( $(cat "$w/out/phase2.end") - $(cat "$w/out/phase2.start") )) s)"
}
pool() {  # FUNCTION, over the rows on stdin, SLOTS at once
  local fn=$1 name block cond
  while IFS=$'\t' read -r name block cond; do
    while (( $(jobs -rp | wc -l) >= SLOTS )); do wait -n; done
    may_start || break
    "$fn" "$name" "$cond" < /dev/null 9>&- &
    sleep 5
  done
  wait
}
stage1() {
  say "stage 1: phase 1 of $(rows | wc -l) worlds, $SLOTS at once"
  pool one1 < <(rows)
  # once more for the void
  pool one1 < <(rows | while IFS=$'\t' read -r name block cond; do
    if [[ -n $(void_of "$name") ]] && ! tried_twice "$name"; then set_aside "$name" "$(void_of "$name")" >&2; printf '%s\t%s\t%s\n' "$name" "$block" "$cond"; fi; done)
}
both() { one1 "$1" "$2" && one2 "$1"; }
stage2() {
  say "stage 2: phase 2 and the grader, $SLOTS at once"
  pool one2 < <(rows)
  pool both < <(rows | while IFS=$'\t' read -r name block cond; do
    if [[ -n $(void_of "$name") ]] && ! tried_twice "$name"; then set_aside "$name" "$(void_of "$name")" >&2; printf '%s\t%s\t%s\n' "$name" "$block" "$cond"; fi; done)
}
judge() { if command -v codex > /dev/null; then "$kit/judge.sh" "$series" >> "$series/run.log" 2>&1 || say "judge: did not finish; the report says which reads are missing"; else say "judge: codex is not on the PATH; run judge.sh later"; fi; }
report() { python3 -I "$kit/report.py" "$series" | tee "$series/report.txt"; }

case $what in
  preflight) "$kit/preflight.sh" "$series" ;;
  stage1) stage1 ;;
  stage2) stage2 ;;
  judge) judge ;;
  report) report ;;
  all)
    [[ -e $series/preflight.ok ]] || "$kit/preflight.sh" "$series" || { say "preflight failed: nothing was run"; exit 1; }
    stage1; report > /dev/null; say "stage 1 is whole: $series/report.txt"
    stage2; judge; report > /dev/null
    [[ -e $series/STOP ]] || touch "$series/DONE"
    say "the series is done: $series/report.txt" ;;
  *) echo "run: all, preflight, stage1, stage2, judge or report" >&2; exit 2 ;;
esac
