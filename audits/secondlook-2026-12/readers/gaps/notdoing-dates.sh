#!/bin/bash
# for each "Not doing" bullet: commit and date its opening words first appeared (pickaxe), and date of last blame
cd .
for f in daemon frontends network plans pricing search store trade process; do
 awk '/^## Not doing/{p=1;next}/^## /{p=0}p&&/^- /' decisions/$f.md | while IFS= read -r l; do
  k=$(printf '%s' "${l:2}" | sed -E 's/[:(;].*//' | cut -c1-48)
  first=$(git log --reverse --format='%ad %h' --date=short -S"$k" | head -1)
  n=$(grep -nF -- "$k" decisions/$f.md | head -1 | cut -d: -f1)
  last=$(git blame -L$n,$n --date=short decisions/$f.md | grep -oE '20[0-9]{2}-[0-9]{2}-[0-9]{2}')
  echo "$f | $first | last $last | $k"
 done; done
