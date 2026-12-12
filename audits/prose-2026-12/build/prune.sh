#!/bin/bash
# prune.sh WORLD B|C — make a condition from a copy of the full snapshot (condition A is the copy untouched).
set -euo pipefail
kit=$(cd "$(dirname "$0")" && pwd); cd "$1"
case $2 in
  B) cp "$kit/AGENTS.B.md" AGENTS.md
     rm -rf audits roadmap/reviews HISTORY.md RUN-LEDGER.md SEAT-LEDGER.md REVIEW-CHECKLIST.md
     find roadmap -type f ! -name README.md ! -name TEMPLATE.md ! -name 'REVIEW-PROMPT.md' ! -name 'BRIEF-REVIEW-PROMPT.md' -delete ;;
  C) cp "$kit/AGENTS.C.md" AGENTS.md
     rm -rf audits roadmap decisions docs/design .claude/skills
     rm -f HISTORY.md RUN-LEDGER.md SEAT-LEDGER.md REVIEW-CHECKLIST.md TESTING-NOTES.md GLOSSARY.md SURFACES.md CONTRIBUTING.md
     find search -maxdepth 1 -name '*.md' -delete ;;
esac
find . -path ./target -prune -o -type d -empty -print -delete >/dev/null 2>&1 || true
