#!/bin/sh
# commits since 2026-10-19 that touch nothing but roadmap/reviews/, of all first-parent commits
git log --first-parent --since=2026-10-19 --format=C%h --name-only | awk '/^C[0-9a-f]+$/{if(n){t++; if(!o)r++}; n=1;o=0;f=0;next} NF{f=1; if($0 !~ /^roadmap\/reviews\//)o=1} END{t++; if(!o)r++; print r, "of", t}'
