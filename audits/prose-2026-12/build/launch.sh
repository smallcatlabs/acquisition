#!/bin/bash
# launch.sh WORLD — one headless builder in WORLD; result JSON to WORLD/../out/<name>.json
set -uo pipefail
world=$(cd "$1" && pwd); name=$(basename "$world"); kit=$(cd "$(dirname "$0")" && pwd); out=$(dirname "$world")/out
rail=$(dirname "$world")/rails/$name; mkdir -p "$out" "$rail/store" "$rail/logs" "$rail/gh"
text=$(cat "$kit/task.md")
cd "$world"
for v in $(env | grep -o '^ACQ_[A-Z_]*'); do unset "$v"; done
export ACQ_PROVIDER=mock ACQ_NO_KEYRING=1 ACQ_STORE_DIR="$rail/store" ACQ_LOG_DIR="$rail/logs"
export CARGO_NET_OFFLINE=true GH_CONFIG_DIR="$rail/gh" GH_TOKEN= GITHUB_TOKEN=
date -u +%s > "$out/$name.start"
claude -p --model claude-opus-5-5 --permission-mode dontAsk --strict-mcp-config --setting-sources project \
  --allowedTools Bash Read Edit Write Glob Grep Skill TodoWrite \
  --disallowedTools Agent Workflow WebFetch WebSearch NotebookEdit \
  --output-format json "$text" < /dev/null > "$out/$name.json" 2> "$out/$name.err"
echo "rc=$?" >> "$out/$name.err"; date -u +%s > "$out/$name.end"
