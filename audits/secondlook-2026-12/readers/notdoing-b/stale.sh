#!/bin/bash
# places outside src/ holding the plan text's stale fold, "N stale (<age>" 
cd .
git grep -nE '[0-9]+ stale \(' | cut -c1-230
echo "-- goldens anywhere with a fold"; git grep -nE 'stale \((<age>|~?[0-9])' -- 'crates/*/tests' | cut -c1-200
echo "-- by date added"; for f in $(git grep -lE '[0-9]+ stale \(' ; git grep -lE 'stale \(<age>'); do echo "$f $(git log --format='%h %ad' --date=short -S'stale (' -- $f | tail -1)"; done | sort -u
echo "-- tonight"; grep -rohE '[0-9]+ stale \([^)]*\)' runs/overnight-2026-12-22/download/*.txt | sort | uniq -c
echo "-- runs/"; grep -rlE '[0-9]+ stale \([0-9]' ./runs --include=*.txt --include=*.md --include=*.log --include=*.out --exclude-dir=notdoing-b | head -20
