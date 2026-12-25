#!/usr/bin/env bash
# trade-check.sh — the sitting's tools and the tables they ship, each held
# to what its own docstring says:
#
#   sheet      the committed sheet is what its script composes
#   split      a fetch is split to the search it follows, in its league
#   category, totals, stats
#              each shipped table is what its committed inputs give
#   sitejoin   the site join keeps its reason precedence
#   sources    a generator refuses an absent input
#   capture    a capture and a query's shape have one reader
#   expected   the category oracle reads a zero beside its own league alone
#   gamediff   the bump's report, and its drift line
#   drift, class, defence, forms
#              the tables the game's export gives, where its clone sits
#
# C198 (the gate checks the generated tables; retired, its reason is this
# comment): the class, defence and forms tables are what their generators
# give from the `poe1` clone, so their `--check`s run wherever the clone
# sits where `tools/sources.py` places it (`ACQ_CLONES` moves it), and must
# pass. CI has no clone, so a local gate is the one place a table that has
# left its generator's rules is seen, and those rules change in ordinary
# fix work. With no clone there they are skipped, with the drift line, by
# one line whose status is `skip`, never `ok`, and the gate's table names
# them (`GATE_SKIPS`, `tools/gate.sh`). A clone off its pin fails each, by
# `sources.require`'s refusal naming the pin. Between bumps the drift line
# holds their headers to the pin (C125, the tables name their export;
# retired, its rule and reason at `tools/game-diff.py`). The category
# table's `--tags` reads the clone too and is not here.
#
# Exit 1 on any failure; the report names each offender.
set -euo pipefail
cd "$(dirname "$0")/.."

fail=0

# ---- the sitting's tools ---------------------------------------------------
for check in "sheet tools/trade-sheet.py --verify" "split tools/trade-split.py --self-test" \
             "category tools/category-table.py --check" "totals tools/totals-table.py --check" \
             "stats tools/trade-stats-table.py --check" "sitejoin tools/site-join.py --self-test" \
             "sources tools/sources.py --self-test" \
             "capture tools/trade_query.py --self-test" \
             "expected search/category/scripts/expected.py --self-test" \
             "gamediff tools/game-diff.py --self-test"; do
  read -r name tool flag <<<"$check"
  if said=$(python3 -I "$tool" "$flag" 2>&1); then
    printf 'ok      %-13s %s\n' "$name" "$(tail -1 <<<"$said" | sed 's/^ok *//')"
  else
    printf '%s\n' "$said" | sed "s/^/$(printf '%-7s ' "$(tr a-z A-Z <<<"$name")")/"
    fail=1
  fi
done

# ---- the tables the clone gives (C198) -------------------------------------
# Where the clone is, read from `tools/sources.py`, never worked out here.
poe1=$(python3 -I -c 'import sys; sys.path.insert(0, "tools"); from sources import POE1; print(POE1)')
if [[ ! -e $poe1 ]]; then
  printf 'skip    %-13s %s\n' clone "no poe1 clone at $poe1: the drift line's and the class, defence and forms tables' checks are skipped"
  if [[ -n ${GATE_SKIPS-} ]]; then echo "the drift line and the class, defence and forms tables (no poe1 clone at $poe1)" >>"$GATE_SKIPS"; fi
else
  for check in "drift tools/game-diff.py --check" "class tools/class-table.py --check" \
               "defence tools/defence-table.py --check" "forms tools/trade-forms-table.py --check"; do
    read -r name tool flag <<<"$check"
    if said=$(python3 -I "$tool" "$flag" 2>&1); then
      printf 'ok      %-13s %s\n' "$name" "$(tail -1 <<<"$said" | sed 's/^ok *//')"
    else
      printf '%s\n' "$said" | sed "s/^/$(printf '%-7s ' "$(tr a-z A-Z <<<"$name")")/"
      fail=1
    fi
  done
fi

exit $fail
