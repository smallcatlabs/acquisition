#!/bin/bash
# any "(A–A)" fold whose two ends print equal, in the tree, all history trees' audits/goldens, and tonight's download
cd .
P='\(([0-9]+[smhd]( [0-9]+[smhd])?) ?[–-] ?\1( ago)?\)|([0-9]+[smhd])–\4\b'
echo tree; git grep -nP "$P" | cut -c1-260
echo download; grep -rnP "$P" runs/overnight-2026-12-22/download/*.txt | sed -E 's/"[^"]*"/"…"/g' | cut -c1-200 | wc -l
echo runs; grep -rlP "$P" --include=*.txt --include=*.md --include=*.log --include=*.csv ./runs --exclude-dir=notdoing-b 2>/dev/null | head -20
