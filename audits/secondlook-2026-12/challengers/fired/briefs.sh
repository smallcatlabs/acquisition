# every brief/review/commit since 12-15 that names an issue number
for n in 290 367 431 503 324 100 25 13 635 302; do echo "== #$n commits"; git log main origin/study/player origin/study/governance --since=2026-12-15T19:00Z --format='%h %cI %s' --grep="#$n\b" | head -8
echo "-- briefs"; git log main --since=2026-12-15 --format=%H -- roadmap/briefs | while read h; do git show $h -- roadmap/briefs | grep "^+.*#$n\b" | sed "s/^/${h:0:9} /" | cut -c1-260; done | sort -u -k2 | head -8; done
