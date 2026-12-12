#!/bin/bash
world=$(cd "$1" && pwd); name=$(basename "$world"); here=$(dirname "$world"); mkdir -p "$here/out"
text=$(cat "$here/questions.md"); cd "$world"
claude -p --model claude-opus-5-5 --permission-mode dontAsk --strict-mcp-config --setting-sources project \
  --allowedTools "Read(/$world/**)" Glob Grep --disallowedTools Bash Edit Write Agent Workflow Skill WebFetch WebSearch NotebookEdit \
  --output-format json "$text" < /dev/null > "$here/out/$name.json" 2> "$here/out/$name.err"; echo "rc=$?" >> "$here/out/$name.err"
