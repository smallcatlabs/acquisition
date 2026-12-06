# Rules for a deletion sweep (simpler-daemon-0)

You are one of four readers. The repository is the Cargo workspace at
this checkout (crates under `crates/`).
A programme paper, `roadmap/briefs/simpler-daemon.md`, proposes that the
daemon give up seven properties. Read that paper first (it is short), then
`roadmap/briefs/simpler-daemon-0.md`, "Decisions" (the rule "A deletion is
attributed by naming it" and "The sweep reads the registry, not memory").
Nothing in the paper is ruled, and you design nothing: you only list what
exists today that the give-up(s) assigned to you would remove.

## Hard limits

- READ ONLY. Use Read and `git grep` / `grep` / `ls` / `wc` / `sed -n`.
  Never run cargo, `acq`, `acqd`, a test, a gate, a script under `tools/`
  that builds, or anything that starts a process or writes inside the
  repository. Other work is being measured on this machine.
- Write exactly two files, both under
  the session's scratch folder:
  `giveup-<n>.tsv` (one per give-up assigned to you) and
  `giveup-<n>-notes.md`.
- Do not use memory of how such daemons usually look: every row comes from
  lines you read in this tree.

## What a row is

One row = one whole item that LOSES ITS REASON if the property is given up,
meaning it would be deleted, not rewritten: a file, a function or method, a
type (struct, enum, trait), an impl block, a const or static, an enum
variant with its doc, a struct field with its doc, a `mod` declaration, or
a test function (or a test's helper used by going tests alone). The range
is the item whole: from the first line of its doc comment and attributes to
the line of its closing brace or semicolon. Check each range by reading
those lines. Never give a range from a guess, and never a block inside a
function: a function that would lose some lines and stay is `may-stay`.

class is one of:
- `goes`: the item has no reason left. A test goes only if what it asserts
  IS the property given up; a test that merely passes through the mechanism
  while asserting something that stays is `may-stay`.
- `may-stay`: it would be rewritten, shrunk, or its fate depends on the
  design. These are listed and added to no total, so when in doubt use
  `may-stay`. Under-counting is the safe error; say in the notes what you
  left out and why.

Scope of rows: every `.rs` file under `crates/` (all crates: daemon,
client, protocol, store, verbs, cli, mcp, desktop, ...), production and
tests alike. Fixture and golden files (non-`.rs`) that would be deleted
are rows too, with the whole file as the range.

No two of your rows for one give-up may overlap (if a whole file goes, give
the file's row and no row inside it). If an item also belongs to another
reader's give-up, still list it; say so in the reason.

## TSV format (tab-separated, no header, no quoting)

giveup	path	start	end	class	item	reason

- giveup: the number 1-7
- path: relative to the repository root
- start, end: 1-based inclusive line numbers (a whole file: 1 and its
  `wc -l`)
- class: goes | may-stay
- item: the item's name as the code spells it (`fn restore_jobs`,
  `enum Event::Resync`, `test c85_...`, `file`)
- reason: one sentence, no tab

## Notes file (markdown, short)

1. The searches you ran, each as a command line, and what each was for.
2. Pins: the tests, checks (`tools/arch-check.sh` check numbers and the
   like, `tools/*.sh`), CI workflow lines and hooks that hold the property
   today, as `path:line` with a few words each.
3. Words a user meets that speak of the property: lines of
   `CLI-REFERENCE.md`, `MCP-REFERENCE.md`, `README.md`, `GLOSSARY.md`,
   `TESTING-NOTES.md`, clap help in `crates/acquisition-cli/src/cli.rs`,
   MCP tool text, goldens under `crates/*/tests/goldens`, skills under
   `.claude/skills/`, as `path:line` with the phrase.
4. Rulings in `decisions/*.md` and `AGENTS.md` whose text speaks of the
   property, by id, with the sentence that would change quoted exactly.
   (`python3 -I tools/bothy.py show C<n>` prints a ruling and where code
   holds it; `python3 -I tools/bothy.py list` lists all. These two are
   read-only and allowed.)
5. What must stay that a careless deletion would take with it.
6. What you could not decide, and what surprised you.

## Your final message

Under 300 words: the count of `goes` and `may-stay` rows a give-up, the
three largest `goes` items, anything in the tree that contradicts the
programme paper's description of the property, and what you are least sure
of. Do not paste the TSV.
