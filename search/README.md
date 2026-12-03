# Item search — the research directory

The evidence item search was designed and checked on, one track per
directory: research and working material, never rulings. The rulings are
`decisions/search.md` and `decisions/trade.md`; the language and the
answer are the `acquisition-search` crate's module docs. A pointer into
this directory that finds no file is read at `40b55e79`, the last commit
that held every track whole.

Looked up, never read whole: `DIGEST.md` by an `S<n>` id; `LEDGER.md` by
its row (the step ledger, the holes ruled, how the design was reached);
`MEASUREMENTS.md` by the block named. A track README is reached only to
verify a claim, and `data/` and `raw/` by pointer only.

## Rules in force

How a track keeps this directory; they bind nothing outside `search/`.
Tighten by adding a line, loosen by deleting one.

1. **A track is a directory; its `README.md` is its one document.** Its
   top is fixed: a status line (`Status: <state> — <date>`; a review
   verdict goes there verbatim, dated), then a headline block of at most
   five bullets. Below that is the track's business. Findings are
   tables; numbers sit in one table; every open question names the one
   experiment or read that closes it; provenance rows point at the
   manifest.
2. **This index points and never summarizes.** One row per track. A new
   track is a directory plus a row; a retired one is deleted and its row
   says so with the commit.
3. **Three bins, three fates.** `raw/` — downloads, page saves, database
   copies: gitignored, local only, each described by a row in the
   track's `MANIFEST.md` (date, source, captured by, access method,
   sha256); dies with the machine; a `raw/` whose track is gone
   (`agent-seat/`, `engine-bench/`, `item-filter/`) is described by that
   track's `MANIFEST.md` under `spikes/rust-playground/search/` at
   `40b55e79`. `data/` — extracts, regenerable: committed, first line
   names the script and the input; survives the close only if the build
   cites it. `scripts/` — committed; survives the close in place only if
   the build names it or a kept table needs it, as `data/` does, kept as
   written and last run when its data's first line says: one that names
   the plan or the observations names the file at `453a4429`. Exception:
   GGG's static-data responses (stats, items, filters, static) are
   committed under `data/` with dated filenames so captures diff across
   leagues; page saves and the JS bundle stay in `raw/` and their
   extraction is what is committed (terms exposure, size).
4. **Narrative has one home per kind.** A session's story is its commit
   message; deliberation is a numbered note; a track README carries
   findings and open questions, never a diary. Review findings are rows
   in a `Review` table at the bottom of the track README, split out only
   when the table outgrows a screen.

## Traps (the data and the tools; add one when it bites twice — a
procedure's traps live with its skill)

- A `cd` inside a compound shell command moves the working directory for every later call in the turn, and parallel calls then fail on relative paths: use absolute paths under `search/`.
- Minified bundles defeat grep's regex limits; slice them with a short Python script.
- Generated extracts are strict JSON (a header comment broke loaders) and CSV written with `lineterminator="\n"` (the default is CRLF and every regeneration diffs); a scrub guard asserts on value patterns such as `"account": {`, never on bare key names.
- engine-bench: a throwaway Rust crate is never a workspace member, or the quality gate builds and lints it; copy the facts database with sqlite's `.backup`, never `cp`, because it is under WAL.
- Files from the game and from Path of Building end lines with CRLF — the `Mod*.lua` tables, the clipboard text in a `fetch`'s `extended.text`: strip `\r` before matching a line end (bit the mod-table parser and the `Item Class:` check in one session); `mod-templates.csv` carries a bare CR inside 260 templates, so open the census files with `newline="\n"` or every line number past the first is off.

## Tracks

| Track | Question | Status |
| --- | --- | --- |
| `item-facts/` | What does an item look like as GGG gives it, and how big is the corpus? | README deleted at `40b55e79`; the files the build names stay |
| `cpp-search/` | What does the C++ app's search do, filter by filter, and how does it stay instant? | README deleted at `40b55e79`; the files the build names stay |
| `trade-query/` | What is the trade site's query language, and which of it means something for a private stash? | README deleted at `40b55e79`; the files the build names stay, the trade import's stat, filter and item captures and its sat searches' hashes among them |
| [`repoe/`](repoe/README.md) | What does the game's own data (RePoE's export, with Path of Building as corroboration) give a stash search that the item JSON does not? | first pass complete — 2026-09-13 |
| [`pseudo-stats/`](pseudo-stats/README.md) | Which mechanism of the ruled model answers each of the site's 298 pseudo stats, on what evidence? | complete; read again over the trade import's sitting — 2026-10-16 |
| [`legacy/`](legacy/README.md) | How well do Path of Building's version-labelled unique variants match the owner's uniques, and what on this machine says a line can no longer be made? | second pass complete — 2026-09-18 |
| [`category/`](category/README.md) | What is the trade site's category of every item the store holds, computed from the game's class and reviewed rules in one place, and what is a captured beast in the private API? | complete; read over the trade import's captures — 2026-10-16 |

The tracks deleted at `40b55e79` are `item-filter/`, `prior-art/`,
`store-as-built/`, `engine-bench/`, `owner-seat/`, `agent-seat/` and
`proposal-audit/`. `search-forms/` is the design dialogue that chose the
surface, history; the owner's words are whole in its file 11. The build
ran under `BUILD-PLAN.md`, whole at `453a4429`, and the inbound trade
translation under `TRADE-PLAN.md`, whole at `16bba23e`; their records are
`SEARCH-SLICE.md` and `TRADE-SLICE.md` at `b6197a82`.

What a track saw that stayed open is a GitHub issue; what the project
declines is a "Not doing" line in `decisions/search.md`. How the search
follows game updates has no track: the dated captures under rule 3 are
the diff, and repoe's Q8 the entry.
