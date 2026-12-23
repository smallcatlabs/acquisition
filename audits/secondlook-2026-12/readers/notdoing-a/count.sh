#!/bin/sh
# lines per area, by the tool and by a plain read
python3 -I tools/bothy.py list | awk '$1=="not" && $2 ~ /^(daemon|network|store|plans|process)$/{n[$2]++;t++} END{for(a in n)print a,n[a];print "total",t}'
for a in daemon network store plans process; do printf '%s ' $a; awk '/^## Not doing/{f=1;next} /^## /{f=0} f&&/^- /{n++} END{print n}' decisions/$a.md; done
