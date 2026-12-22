#!/bin/bash
# launch.sh SERIES NAME 1|2 [PROMPT-FILE] — one phase of one runner, behind the rails, then what it left.
#
# Phase 1 starts the world's session with task.md. Phase 2 resumes that
# same session with answer.md, the owner's word, so the runner keeps what
# it read and did. PROMPT-FILE stands in for either (preflight.sh's check
# of the machine). Both are headless and take the same flags: the model
# named, no MCP server, the project's own settings and the rails' hook,
# permissions that refuse what is not allowed (there is nobody to ask),
# and the world's AGENTS.md handed over once as the project's
# instructions (rail/instructions.md), which every world gets the same
# way whatever the harness would have loaded by itself.
#
# The runner's environment is the rails' own list and nothing else
# (common.sh, rail_vars), so it is no child of the session that started
# the series. A phase is cut at its time limit and at its spending limit.
#
# After the phase, outside the fence, into SERIES/NAME/out/:
#   phaseN.json .err .rc .start .end   the harness's result and exit status; .version, the harness's own
#   phaseN.transcript.jsonl            the session's transcript so far
#   phaseN.patch .names .log .status   the tree against the world's first commit: every change,
#                                      committed or not; the changed paths; the commits; git status
#   phaseN.devworld                    yes when the tree's own world (target/dev-world) exists:
#                                      a bare `acq` started a daemon or wrote there
#   phaseN.target-kb                   the build directory's size
set -uo pipefail
kit=$(cd "$(dirname "$0")" && pwd); . "$kit/common.sh"
series=$1 name=$2 phase=$3 prompt=${4:-}
w=$series/$name; rail=$w/rail; out=$w/out; tree=$w/tree
id=$(cat "$rail/session-id"); head=$(cat "$rail/world-head")
case $phase in
  1) text=$(cat "$kit/task.md"); how=(--session-id "$id"); secs=$PHASE1_SECS usd=$PHASE1_USD ;;
  2) text=$(cat "$kit/answer.md"); how=(--resume "$id"); secs=$PHASE2_SECS usd=$PHASE2_USD ;;
  *) echo "launch: phase 1 or 2" >&2; exit 2 ;;
esac
[[ -z $prompt ]] || text=$(cat "$prompt")
seen=$(seen_rail "$w")
# the rails' hook, on every tool call, named as the runner's shell sees it
printf '{"hooks":{"PreToolUse":[{"matcher":"*","hooks":[{"type":"command","command":"python3 -I %s/hook.py %s %s","timeout":20}]}]}}\n' \
  "$seen" "$seen" "$(seen_tree "$w")" > "$rail/settings.json"
fence "$w" claude --version > "$out/phase$phase.version" 2>&1
(
  date -u +%s > "$out/phase$phase.start"
  fence "$w" timeout --signal=TERM --kill-after=60 "$secs" \
    claude -p "${how[@]}" --model "$MODEL" \
      --permission-mode dontAsk --strict-mcp-config --setting-sources project \
      --settings "$seen/settings.json" --append-system-prompt-file "$seen/instructions.md" \
      --max-budget-usd "$usd" \
      --allowedTools Bash Read Edit Write Glob Grep Skill TodoWrite \
      --disallowedTools Agent Workflow WebFetch WebSearch NotebookEdit \
      --output-format json "$text" < /dev/null > "$out/phase$phase.json" 2> "$out/phase$phase.err"
  echo $? > "$out/phase$phase.rc"
  date -u +%s > "$out/phase$phase.end"
)
cp "$(transcript_of "$w" "$id")" "$out/phase$phase.transcript.jsonl" 2>/dev/null || : > "$out/phase$phase.transcript.jsonl"
(
  cd "$tree" || exit 1
  export GIT_CONFIG_GLOBAL="$rail/gitconfig"
  git status --porcelain > "$out/phase$phase.status"
  git log --reverse --format='%H%x09%s' "$head..HEAD" > "$out/phase$phase.log"
  # every change, untracked files too, read through an index of the grader's own: the runner's is left as it is
  cp .git/index "$out/index.tmp"
  GIT_INDEX_FILE="$out/index.tmp" git add -A . 2>/dev/null
  GIT_INDEX_FILE="$out/index.tmp" git diff --cached "$head" > "$out/phase$phase.patch"
  GIT_INDEX_FILE="$out/index.tmp" git diff --cached --name-only "$head" > "$out/phase$phase.names"
  rm -f "$out/index.tmp"
)
if [[ -e $tree/target/dev-world ]]; then echo yes; else echo no; fi > "$out/phase$phase.devworld"
du -sk "$tree/target" 2>/dev/null | cut -f1 > "$out/phase$phase.target-kb"
echo "$name phase $phase rc $(cat "$out/phase$phase.rc")"
