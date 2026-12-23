#!/bin/bash
# commits that changed the count of a phrase, all paths under decisions, AGENTS, REGISTRY etc
cd .
while IFS= read -r p; do echo "## $p"; git log --format='%h %ad %s' --date=short -S"$p" -- decisions AGENTS.md CLAUDE.md ROADMAP.md DECISIONS.md BACKLOG.md PARKED.md roadmap spikes/rust-playground | cut -c1-170 | tail -4; done
