#!/bin/bash
# test lines (crates/*/tests, unit/tests, src/**/tests*) and data per crate at a set of commits
for c in "$@"; do
 echo "@ $c $(git log -1 --format=%cs $c)"
 git archive $c crates | tar -x -C "$W" 2>/dev/null
 for d in "$W"/crates/*/; do n=$(basename $d)
  t=$(find $d \( -path '*/tests/*' -o -name 'tests.rs' \) -name '*.rs' -print0 | xargs -0 cat 2>/dev/null | wc -l)
  printf '%s=%s ' ${n#acquisition-} $t; done; echo
 rm -rf "$W/crates"
done
