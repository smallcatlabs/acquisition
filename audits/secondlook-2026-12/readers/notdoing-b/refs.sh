#!/bin/bash
# do the paths, flags, verbs, ids named by the lines exist at origin/main and at main
cd .
for r in origin/main main; do echo "== $r"
for p in roadmap/briefs/desktop-design.md search/M3-LEDGER.md audits/corpus-layout-2026-12/STEPS.md crates/acquisition-plan/unit/tests/listing_before.rs crates/acquisition-cli/src/web/mod.rs; do git cat-file -e $r:$p 2>/dev/null && echo "yes $p" || echo "NO  $p"; done
for i in C202 C209 C213 C187 C156 C53 C235 C236 C96 C98 C102 C79 C73 C195; do n=$(git grep -hE "^- \*\*$i " $r -- decisions AGENTS.md | wc -l); echo "$i $n"; done | tr '\n' ' '; echo
git grep -c 'After #567 and #568' $r -- audits/corpus-layout-2026-12/STEPS.md
git grep -cE 'ACQ_MOCK_WINDOW_DIVISOR' $r -- crates/acquisition-daemon/src/mockggg.rs
git grep -c 'S106' $r -- search/DIGEST.md; done
for i in 46 202 303 388 451 452 481 482 488 489 491 567 568 570 575 582 629; do printf "#$i "; done; echo
