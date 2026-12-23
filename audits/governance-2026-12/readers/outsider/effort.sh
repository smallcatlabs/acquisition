#!/bin/sh
# Where the commits since the pre-release went, by path (a commit may count in several rows).
R="${1:-v1.0.0-alpha.1..HEAD}"
n() { l=$1; shift; printf '%6s  %s\n' "$(git rev-list --count --no-merges $R -- "$@")" "$l"; }
printf '%6s  all, merges out\n' "$(git rev-list --count --no-merges $R)"
n 'any crate' crates
n 'desktop page or window rules, or web pages, or CLI/MCP crates' crates/acquisition-cli crates/acquisition-mcp crates/acquisition-desktop crates/acquisition-window
n 'crates, tests aside' crates ':(exclude,glob)crates/*/tests/**' ':(exclude,glob)crates/*/unit/**' ':(exclude,glob)crates/*/src/**/tests/**'
n 'the words a user reads (README, CLI-REFERENCE, MCP-REFERENCE)' README.md CLI-REFERENCE.md MCP-REFERENCE.md
n 'the desktop window (its two crates)' crates/acquisition-desktop crates/acquisition-window
n 'acq web' 'crates/acquisition-cli/src/web*' 'crates/acquisition-cli/tests/web*' 'crates/acquisition-cli/tests/goldens/web'
n 'the daemon' crates/acquisition-daemon
printf '%6s  only outside crates/\n' "$(git log --no-merges --format=%H --name-only $R | awk '/^[0-9a-f]{40}$/{if(h&&!c)k++;h=$0;c=0;next} /^crates\//{c=1} END{if(h&&!c)k++;print k}')"
