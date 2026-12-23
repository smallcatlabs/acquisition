#!/bin/sh
# Every "## `acq ...`" heading of CLI-REFERENCE.md and "### `tool`" of MCP-REFERENCE.md
# with the first commit date at which the file held it (oldest first), then what left.
for f in CLI-REFERENCE.md MCP-REFERENCE.md; do
  echo "== $f"
  git log --reverse --format='%h %ad' --date=short -- "$f" | while read h d; do
    git show "$h:$f" 2>/dev/null | grep -E '^(## `acq|### `)' | sed "s/^/$d /"
  done | sort -k2 -k1,1 | awk '{d=$1;$1="";k=$0; if(!(k in a)||d<a[k])a[k]=d; if(!(k in z)||d>z[k])z[k]=d} END{for(k in a)print a[k],"last",z[k],k}' | sort
done
