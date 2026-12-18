# Brief: sort each test into six buckets

You are one of seventeen readers. Each of you is given a list of test functions from one Rust workspace at /home/user/acquisition and sorts every one into the same six buckets. Your rows are merged into one table and pivoted, so the lists below are closed: use the words exactly as written. You are a peer: where a bucket does not fit, say so; that is a finding.

## Why

The owner wants to reason forward from what the test code does today. A script has counted where each test is and how long. It cannot see what a test is for. You can, by reading it. Read `AGENTS.md` at the repository's root first: it says what the product is, names the five invariants, and explains "ruling" (`C<n>`).

## Your input and output

- **Input:** your slice, a CSV with `file,line,name,lines`. `line` is where the test's `fn` stands. Read every test in it, whole, and whatever helper in the same file you need to understand it.
- **Output:** a CSV at the path your assignment names, one row per test of your slice, no test left out and none added, with this header:

  `file,line,name,protects,holds_still,oracle,path,origin,overlap,sure,note`

  Copy `file`, `line` and `name` from the slice unchanged. `sure` is `y` or `n`. `note` is at most twelve words, only where `sure` is `n` or a bucket did not fit; quote it if it holds a comma.

## The six buckets

Judge the test by what it asserts, not by its name.

### 1. `protects`: what would a user lose if this test were gone and the bug it catches shipped?

Take the **first** that applies, in this order:

1. `ggg` — the daemon would send GGG a request it should not: too early, too many, during a block, retried, sent twice, as the wrong account, with a token to the wrong host, with the wrong user-agent; or another site could make it send. Anything that costs standing with GGG.
2. `secrets-and-data` — a token or secret exposed or stored in plain text; the user's own writing lost, clobbered or mixed up (prices, notes, policies, saved searches); the facts' history, a backup or a migration losing or corrupting data; a write to the wrong world or account.
3. `right-answer` — the content of an answer the user acts on is wrong: which items a search matches, a count, a price or amount, a plan's actions, what is stale, an estimate, a job's reported state.
4. `keeps-working` — the tool fails to start, stop, recover or upgrade; hangs or crashes where it should refuse; two versions cannot talk; a file of an older format cannot be read.
5. `words` — the answer's content is right but what is printed or drawn is not what was meant: a sentence, a layout, an order of keys, a size, help text, an offer's wording, a document kept in step with the tool.
6. `nothing` — no user would meet the bug: the test checks the test machinery itself (a harness, a mock, a generator, an oracle), or a rule of how the code is written.

Telling 3 from 5: if the test would still pass after the sentence was reworded, it is `right-answer`; if it pins the sentence, `words`. A golden of a whole printed document is `words` unless the test says a value is its point.

### 2. `holds_still`: what could change, with no user able to tell, and break this test?

- `boundary` — nothing could. It drives only what a user or another program meets (a command line and its output, the protocol, a function of the crate's public API, a file format, a page) and would survive any rewrite inside. A test-only door that stands for the real boundary counts as the boundary: the daemon's in-process scenario runner stands for the protocol, a process harness for the binary.
- `inside` — it names something no user meets: a private function or field, a `#[cfg(test)]` door used to set or read internal state, a table of the SQL schema, an internal type's shape, the order of internal steps, a mock's internals.
- `exact-text` — it would break if a sentence, key order, spacing or layout changed while the meaning stayed.

If both `inside` and `exact-text` apply, choose `inside`.

### 3. `oracle`: how does the test know the right answer?

Choose the one that carries most of its assertions.

- `typed` — expected values written by hand in the test.
- `recorded` — compared with a stored golden or fixture file that a flag regenerates.
- `second-statement` — compared with another implementation or another surface: the MCP against the CLI, a model, a reference function, another crate's answer.
- `rule` — something that must hold of every run or input: never over the limit, round-trips, no token in any file, counts sum.
- `capture` — compared with a recording of the real trade site or the real GGG API.
- `no-failure` — it asks only that something succeeds, ends, or does not panic or hang.

### 4. `path`: how does it get to what it checks?

- `ordinary` — a normal use.
- `refusal` — the user or agent did something wrong or asked for what is not there, and is told.
- `forced` — the test makes an event the user did not cause and normal use rarely meets: a crash, a kill or restart mid-operation, a race between two actors, a corrupt, truncated or old-version file, a disk or keyring failure, a server error (429, 5xx, a Cloudflare block), a timeout, a clock jump, a held lock.
- `generated` — its inputs come from a generator, a seed, a property-test strategy or an exhaustive walk.

If a generated test also forces events, choose `generated`.

### 5. `origin`: why does the test exist, as far as its text says?

- `fault` — it names an incident: a bug, an issue (`#123`), a seat, a review, a live run, an audit finding, "regression", "found".
- `ruling` — it is named for or cites a ruling (`C<n>`, a name starting `c<digits>_`) and names no incident.
- `feature` — neither: it reads as written with the code it tests.
- `unknown`.

### 6. `overlap`: is the same thing held elsewhere? Answer only from evidence you have seen.

- `says-lower-crate` — the test or its comments say the rule belongs to a lower crate and this test holds only this layer's share.
- `says-other-frontend` — it says the same is pinned for another frontend, or it exists to make two frontends agree.
- `same-slice` — you read another test in your slice that would fail for the same bug. Name it in `note`.
- `none-seen`.

## Worked examples

| Test | protects | holds_still | oracle | path | origin |
| --- | --- | --- | --- | --- | --- |
| A daemon test that resets the limiter and checks a full window still holds a send | ggg | inside | typed | forced | ruling |
| An MCP test checking each pricing tool's answer equals what the CLI prints | right-answer | boundary | second-statement | ordinary | feature |
| A CLI test comparing every search page with a stored golden | words | exact-text | recorded | ordinary | feature |
| A store test: two connections write one annotation, exactly one wins, nothing is clobbered | secrets-and-data | boundary | typed | forced | ruling |
| A search test with a hand-built stash, a query and the ids expected back | right-answer | boundary | typed | ordinary | feature |
| A test that the harness's own journal reader rejects a bad journal | nothing | inside | typed | ordinary | feature |
| A seeded simulation checking no schedule ever exceeds the limit | ggg | boundary | rule | generated | feature |
| A CLI test named for a seat fault: a printed command, run as printed, works | keeps-working | boundary | no-failure | ordinary | fault |

## Rules

- **Read-only.** No edits under /home/user/acquisition. No cargo, no tests, no `acq` or `acqd`, nothing that contacts a network host. `Read`, `grep` and `sed -n` are your tools. You may write only your output file.
- **Every row is a reading.** Do not fill rows by a script or by the test's name alone. If you run short, stop and say how many rows you finished and where you stopped; an honest partial file is worth more than guessed rows.
- **Independence.** Do not read other readers' output files.
- No AI model names anywhere.

## Your final message, at most 250 words

1. Rows written, and rows marked `sure` = `n`.
2. Any bucket or value that did not fit, with one example each.
3. Up to five **patterns** you saw across your tests that a table of buckets would not show: a recurring shape of test, a setup written out again and again, a helper everything leans on, a group of tests that are one table written as many functions, a kind of assertion repeated. Give a count where you can.
