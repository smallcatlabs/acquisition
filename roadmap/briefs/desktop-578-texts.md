# desktop-578-texts — The sentences of an apply are made by the verbs, and the terminal prints them

Issue #578, the first of its four briefs: `desktop-578-round`,
`desktop-578-door` and `desktop-578-window` follow, and the last one's
close closes #578. Builder: Opus.

## Goal

Every sentence `acq refresh --apply` prints, before its wait, while it
waits and at its end, is made by a function of the verbs, and `acq`
prints what it printed, byte for byte. Nothing a player sees changes.
The desktop window's Update then shows these sentences, made by the
same functions, with no wording of its own.

## Inputs

- C232 (a click in the window is a command typed at the terminal: its
  meaning and its words; a fault it shows is fixed in the verbs).
- C46 (shared semantics live in Rust), C143 (a shared text names no
  frontend's flag; a way on is spelled per surface), C53 (a text is a
  function of its document), C122 (pinned once, at the lowest crate),
  C153 (one golden per wording), C165 (a job's end says its times),
  C116 (no id in user-facing text).
- `roadmap/reviews/desktop-578-round-brief-f52abca8c.md`, findings 2, 3
  and 8, which this brief answers.
- CI: `TEMPLATE.md`'s two commands, and its rule for a red run.

## Decisions

1. **Three texts of an apply become verbs functions, and the CLI prints
   what they return.**
   - Before the wait: the `applying N requests as job J` line, which
     `apply_plan` formats inline, and the nothing-to-do text
     (`render_nothing_to_do`, `nothing_to_do` and the plan's
     `facts_line`). A spent plan's note is the verbs' already. Update on
     a fresh league is the commonest click, so its sentence must be the
     terminal's.
   - While it waits: `progress_line` with `job_line`, `children_line`
     and `closure_words`, and the times a terminal reading's line ends
     with, which `Progressor::report` appends today (`times_said`). One
     function says the line whole, times included; `Progressor` keeps
     the tty's redraw and its pace, and no words.
   - At the end: `job_report` with `child_rows`, the way on's line, the
     line of what changed (`changes_line`) and the line of what is left
     (`remaining_line`'s sentences).
   They move as they are, with the unit tests that hold them. A helper
   another renderer of the CLI also calls (`dur`, `policy_window`,
   `requests`, `at_cap`) moves and is called from there, never copied.
2. **A command a sentence names is an argument its caller spells.** No
   moved function takes a `Spelling`: none of these commands is a `Way`
   every surface spells, and the CLI builds each as it does today. With
   none given, the clause that names it is left out and the rest stands:
   - `acq result <id> --json` in the report: the line "what it fetched
     is kept with the result" is left out, and "and N more failed" ends
     there.
   - `acq store events …` after the changes: no parenthesis.
   - the plan command in what is left: `left: N more are planned now
     (…)`, beside `left: nothing — every covered entry is fresh`. Given,
     it is today's sentence whole, `next: … ; plan and apply until the
     plan says nothing to do`: that tail is a terminal's procedure, so
     it goes with the command.
   - the wait hint inside the `applying` line: the caller's string, and
     `wait_hint` stays the CLI's.
3. **The way on's line reads the result's offers, and counts no rest.**
   Its caller offers first, with its `Surface`, as `apply_plan` does
   (`Landed::offered`, `JobResult::offered`). The function says the way
   on's words and the first offer's line. ", and N more in `--json`'s
   offers" names a CLI flag, so the CLI's `way_on_line` stays, as the
   wrapper that appends it. A result never offered has no offer, and
   its line is the way on's words alone, by the branch the function has
   today: the reason is kept either way.
4. **Nothing else moves.** Pricing's and the shop's `facts_line`, the
   store status's `status_facts_line`, `acq web`'s own `closure_words`
   and the rest of `acq refresh --plan`'s rendering stay where they
   are, and no surface's words change.

## Find first

Each lists candidates; the report says which are in scope. None is an
acceptance command.

- The texts, their callers and helpers (it also finds pricing's and the
  store's, which stay):
  `git grep -n -e progress_line -e job_line -e children_line -e closure_words -e times_said -e job_report -e child_rows -e way_on_line -e changes_line -e remaining_line -e wait_hint -e nothing_to_do -e facts_line -e '"applying ' -- crates/acquisition-cli/src ':!crates/acquisition-cli/src/web'`
- What holds the terminal's bytes, none of which may move (the progress
  line's end and a failure's rows and way on among them):
  `git grep -l -E 'applying [0-9]|more are planned now|since the apply started|next in ~|lists every id|nothing to do|: done; submitted |child jobs failed|own result says why|closed: ' -- crates/acquisition-cli/tests crates/acquisition-mcp/tests`
- The way on, its offers and the surfaces that spell them:
  `git grep -n -e 'fn offered' -e 'fn offer' -e 'struct WayOn' -e 'Surface for' -e 'more in' -- crates/acquisition-verbs crates/acquisition-cli/src crates/acquisition-mcp/src`

## Done when

- This prints nothing:
  `git grep -n -E 'fn (progress_line|job_line|children_line|closure_words|times_said|job_report|child_rows|changes_line|nothing_to_do|render_nothing_to_do)\b|fn facts_line\(plan|"applying ' -- crates/acquisition-cli/src ':!crates/acquisition-cli/src/web'`
  The CLI keeps `way_on_line`, `remaining_line` and `wait_hint`, each
  a caller that spells a command, and `Progressor`.
- `git show --stat` of each commit names no golden, no `Cargo.toml`,
  and no file under `crates/acquisition-mcp`, `-protocol`, `-daemon`,
  `-client`, `-desktop` or `-window`.
- Verbs unit tests: the progress line of a terminal reading ends with
  its times; each text of decision 2 with its command and with none;
  one failure with several ways on, offered by a surface that spells
  them and never offered: both say the reason, the first says one
  command line and no count, the second none.
- A CLI unit test of `way_on_line` over that failure: the count of the
  rest, which no test and no golden holds today.
- `tools/gate.sh` exits 0 on the last tree.

## Not in scope

- `refresh::Round`, the wait's reading, Stop and the document:
  `desktop-578-round`. The window's door: `desktop-578-door`. Its
  routes, its page and the measurement: `desktop-578-window`.
- Pricing's, the shop's and the store status's lines, `acq web`'s
  closure words (C191), and the MCP's documents.
- A way on a window spells, and a `Surface` for the desktop program.
- Any request or answer on the wire, and any crate edge. Stop and say
  so if one is needed.
- A tab said by its name in a report's rows (#182): file it.

## Rules

`TEMPLATE.md`, and:
- One heavy job at a time on this machine: `free -g` before each.
- Do not push, write no close commit, and do not touch
  `roadmap/README.md`.

## Report

`TEMPLATE.md`.
