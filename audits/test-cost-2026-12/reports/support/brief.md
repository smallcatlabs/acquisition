# Brief: say what the test support code is

You are one of seven readers. The Rust workspace at /home/user/acquisition has about 130,000 lines inside test functions and, beside them in the same test files, about 58,000 lines that are in no test: helper functions, builders, harnesses, tables, models. Nobody has looked at that second part. The owner has no picture of what it contains or what could reduce it. Your job is to give him one, for your slice, from the code. You are a peer: describe what is there, and say plainly what you would do about it.

Read `AGENTS.md` at the repository's root first: it says what the product is and what a "ruling" (`C<n>`) is. Another group of readers is sorting the test functions themselves; leave those to them, but read as many tests as you need to see how a helper is used.

## Your input

- `files-N.csv`: the test files of your slice, with how many tests each holds and how many lines of support code and comment stand outside them.
- `helpers-N.csv`: every top-level function in those files that is not a test, with its line and length. This list is from a script and misses what is not a function: types and their `impl`s, constants, statics, macros, tables written as `const`. Look for those too.

## What to produce

### A. One row per helper function

A CSV at the path your assignment names, one row for every row of `helpers-N.csv`, with this header:

`file,line,name,role,stands_for,reach,twin,fate,note`

Copy `file`, `line`, `name` unchanged. The values are closed lists; use the words exactly.

**`role`: what the helper is.**

- `case-table` — it returns or holds rows of test cases: inputs with their expected answers. It is test content, written as code.
- `world-builder` — it makes the data or state a test runs on: a stash, an item, an account, a store, a seeded world, a response body.
- `driver` — it performs an action on the product: runs a command, calls a tool, sends a request, steps a scenario, clicks a page.
- `reader` — it pulls a value out of an answer or an output so a test can assert on it: a field of JSON, the ids of a result, the lines of stderr.
- `checker` — it asserts: a rule every answer must meet, a comparison with a golden, an oracle over a journal.
- `model` — a second statement of the product's behaviour: a reference implementation, a simulation, a generator of inputs with their expected outputs.
- `plumbing` — isolation, temporary directories, process start and stop, environment, waiting, naming, normalising text.
- `other`.

**`stands_for`** — at most eight words: what part of the product it wraps, feeds or replaces (for example "the stash-tab response body", "acq search --json", "the limiter's window arithmetic").

**`reach`** — `boundary` if it uses only what a user or another program meets (a command line, the protocol, the crate's public API, a file format, a page); `inside` if it names something no user meets (a private field or function, a test-only door into internal state, the SQL schema, an internal type's shape).

**`twin`: is the same helper written elsewhere?** Answer from what you have seen.

- `twin-in-slice` — another function in your slice does the same job (same or another name). Name it in `note`.
- `twin-elsewhere` — you know of one outside your slice (a `grep` across `crates/` for the name is allowed and encouraged). Name where in `note`.
- `none-seen`.

**`fate`: what could become of it, in your judgement.**

- `product-could-provide` — it exists because the product lacks something a test needs: a typed document to read an answer into, a builder, a constructor, a deterministic mode. If the product provided it, the helper would go.
- `shared-kit` — one shared version, at the lowest crate that can hold it, would replace it and its twins.
- `data-file` — it is data, and could leave the compiled code for a file one runner reads.
- `inline` — it serves one test, or is so small that it hides more than it saves.
- `keep` — it is the right thing in the right place.

`note` is at most fifteen words; quote it if it holds a comma.

### B. A short report

Markdown at the path your assignment names, at most 150 lines, for a reader on a phone who has never seen this code. Conclusion first, plain words, no account of how you worked, no AI model names.

1. **What the support code in this slice is**, in five lines.
2. **The anatomy**: lines by role (count them from your rows and from what is not a function), and the ten largest pieces, each with what it is and what it stands in for.
3. **What is written again and again**: the same builder, reader or driver made in several files, with names and counts.
4. **What the tests lean on that the product does not provide**: where a helper exists only because the product's own types or functions are awkward to test with.
5. **What reaches inside**, and what would break it.
6. **What would make most of this unnecessary**: your best ideas, not limited to tidying. The owner is open to changing what the product provides, how test data is held, and what a test is.
7. **What was read whole, sampled, and not opened.**

## Rules

- **Read-only.** No edits under /home/user/acquisition. No cargo, no tests, no `acq` or `acqd`, nothing that contacts a network host. `Read`, `grep`, `sed -n`, `wc` and `git log` are your tools. You may write only your two output files.
- **Every row is a reading**, not a guess from the name. If you run short, stop and say how many rows you finished; an honest partial file is worth more than guessed rows.
- **Independence.** Do not read other readers' output files.

## Your final message, at most 300 words

Lines by role for your slice; the three largest pieces and what they are; the most repeated helper; your single best idea for making this support code unnecessary; how many rows you wrote.
