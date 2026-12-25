#!/usr/bin/env bash
# notices-check.sh — every crate a shipped target links is named in the
# third-party notices (`about.toml` says why the notices are generated
# over every target, and why this check exists). By name: a crate two
# targets declare under one name may be listed at the other's version.
#
#   tools/notices-check.sh <THIRD-PARTY-NOTICES.md>
#
# The targets are every triple `release.yml` names, read as the gate's
# `features` stage reads them (`release_targets`, `tools/gate.sh`).
set -euo pipefail
[ $# -eq 1 ] || { echo "usage: $0 <notices.md>" >&2; exit 2; }
notices=$1
targets=($(grep -oE '\b[a-z0-9_]+-(apple|pc|unknown)-[a-z0-9]+(-[a-z0-9]+)?\b' .github/workflows/release.yml | sort -u))
[ ${#targets[@]} -gt 0 ] || { echo "notices-check: release.yml names no target triple, so nothing would be checked" >&2; exit 2; }
missing=0
for t in "${targets[@]}"; do
    crates=$(cargo tree --locked --workspace --all-features --target "$t" -e normal \
        --prefix none --format '{p}' | awk '{print $1}' | sort -u)
    for c in $crates; do
        grep -q "^- $c " "$notices" || { echo "notices-check: $t links $c, which the notices do not name" >&2; missing=1; }
    done
done
[ $missing -eq 0 ] || exit 1
echo "notices-check: ok — every crate of ${#targets[@]} targets is named"
