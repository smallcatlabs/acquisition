#!/bin/bash
# last text of each deleted desktop/window brief and review
cd .
O=runs/overnight-2026-12-22/secondlook/gaps/deleted
git log --diff-filter=D --format='@%h' --name-only -- 'roadmap/briefs/*desktop*' 'roadmap/reviews/*desktop*' 'roadmap/briefs/*window*' 'roadmap/reviews/*window*' | while read l; do
 case "$l" in @*) h=${l#@};; "") ;; *) git show "$h^:$l" > "$O/$(basename $(dirname $l))-$(basename $l)";; esac; done
