# Evidence for part two

This folder holds the scripts, tables and hand-classed sheets that the
nine chapters of part two cite in their evidence notes. Each chapter's
folder keeps the layout its note uses: a case's own files at the top,
the breaker's under `attack/`, the reviser's under `revision/` or
`revise/`, other scripts under `scripts/`, and the blind readers'
sheets and marks under `classers/`. Tables that more than one case
reads are under `shared/`.

## How the folder was made

The study worked in a private folder beside the repository. Its files
were copied here by one export pass, file by file, after each was read
and judged against three rules:

1. No text of a private working session is published: neither what the
   owner typed to an agent nor what an agent wrote back to him, except a
   quotation that a chapter itself prints. Text from the public
   repository (commit messages, saved reviews, issues, rulings) is
   public and is kept.
2. No private person is named, and no game account name is published.
   The owner's name and GitHub handle remain where a table of public
   commits, issues or pull requests carries them, as the public history
   does.
3. No absolute path of the machine the study ran on, no email address,
   no key or token, and no session id.

What the pass changed, in general:

- In scripts, each absolute path was replaced by a variable set at the
  top: `EVIDENCE` (this folder), `SHARED` (`shared/` here) and the
  environment variables below. The lines that compute were not
  otherwise rewritten. A script whose input is private carries a first
  line saying so.
- In tables, local paths became `<repo>/` or `<local path>`, email
  addresses `<email>` (this includes the assistant's address in the
  public commit trailers), a game account name `<account>`, and a
  session id `<session>`. The fifteen sessions drawn for the forgetting
  case's reading count are labelled `S01` to `S15` instead.
- In hand-made sheets, a quotation that appears neither in a chapter
  nor in the public repository was replaced by `"[words withheld]"`. A
  column made of glosses of private messages was emptied and its cells
  read `[withheld]`; the column is kept so that the scripts still run
  on the published sheet.
- Each case's `predictions.md` is published with session ids removed.

Paths inside these files are as they were when the study ran. Part
one's reports then sat directly under `docs/agentic-development/` and
part two under `part-two/` there. On 7 December the two parts were
moved into `part-1/` and `part-2/`. The files here were not rewritten
to match, so a line such as `docs/agentic-development/08-playbook.md:12`
now means `part-1/08-playbook.md`, line 12, and "the part-two
directory" means `part-2/`.

The scripts are working tools, kept as they were run. They were written
fast, by agents, to answer one question each; they are not a library
and were not tidied for publication.

## Re-running

Run each script with `python3 -I <script>` from any directory. The
scripts read:

- `ACQ_REPO`: a checkout of the public repository at the freeze,
  commit `2db7dc95`. Scripts that take a repository argument use it
  when none is given.
- `ACQ_QT_REPO`: a checkout of the C++ application's repository; only
  `shared/github/build_qt.py` reads it.
- `ACQ_TRANSCRIPTS`: the private index of the working sessions (the
  owner's messages, the agents' text, their questions and briefs, and
  the session list with times). It is not published.
- `ACQ_SESSION_LOGS`: the raw session logs the index was built from.
  Not published.

A script that reads `ACQ_TRANSCRIPTS` or `ACQ_SESSION_LOGS` says so on
its first line. Its published output holds counts and rates only; a
reader can check its method but cannot re-run it. Some scripts also
write files that were withheld; those scripts are published so the
method can be read.

Some tables are too large to publish (over 400 KB each, and the whole
folder is held under 3 MB). Their builders are here instead:

- `shared/git/commits.tsv` and the weekly commit counts: `shared/git/commits.py`
  (with `pathclass.py`), from `ACQ_REPO`.
- `shared/steps/findings.tsv` (each finding of each saved review):
  `shared/steps/build_tables.py`, from `ACQ_REPO`.
- `shared/github/ci-runs.tsv` and the CI job logs that
  `forgetting/attack/ci_steps.py` and `forgetting/revise/per_case.py` read:
  `shared/github/build_gh.py` and `sample_jobs.py`, from the
  repository's GitHub API answers saved with `gh`, which are not
  republished here.
- `shared/claims/whole/claims.jsonl`: `shared/claims/whole/build_claims.py`
  from the entry modules beside it.
- `forgetting/retired_sample.txt`, `forgetting/counts_per_commit.tsv`,
  `forgetting/tax_commits.tsv` and `forgetting/attack/rename_aware.tsv`:
  the scripts of the same names, from `ACQ_REPO`.
- The step close messages the delivery case read (`close-messages.txt`):
  `git log --grep='^Step: '` in `ACQ_REPO`.

## Per case

### forgetting

Published: the counting scripts and their tables, the removal events,
the samples and their classings, the breaker's checks under `attack/`,
the reviser's under `revise/`, and the reading count's script and
summaries. Changed: `removal_events.tsv` (the evidence column, made of
private messages, emptied; other quotations withheld where private),
`ask_removals_hand.tsv` (the question and answer columns emptied), the
breaker's class sheets (private quotations withheld), and the reading
count's tables (sessions relabelled, titles emptied). Withheld: the
pre-retirement tree copy and the context files read for the samples
(private session text), the unredacted list of removals asked for, and
the drawn session list (session ids, titles and start times).

### rebuilds

Published: the cost and hour scripts, line counts and ratios, the
claim and fault sheets, the ease proxy, and the outside design's
prompt, answer and inputs. Changed: `cost.tsv` (session ids emptied),
`cost_summary.txt` and `attack/owner_hours.txt` (the list of the
owner's clock hours removed), `attack/ratios.py` (private quotations
in its description withheld), the two sheets (private quotations
withheld), and `outside-design/input/API-FACTS.md` (a game account
name removed; the file is otherwise the repository's
`docs/design/network-ground-truth.md`). Withheld: the outside design's
run transcript, the queue-message scripts and their output, the
breaker's transcript extracts, and the working folder.

### delegation

Published: the scripts that count, draw and tally the questions, the
grant and absence scripts, the rule and invariant histories, and the
tallies. Changed: the class sheets (the reason and note columns,
glosses of private questions, emptied), `grant_gaps.txt` and
`attack/batch_vs_grant.txt` (the per-absence lines, with times and the
owner's last messages, removed; totals kept), `attack/compare.txt`
(per-question times and glosses removed), and the grant scripts (the
labels of the grant messages, paraphrases of them, emptied; their
times kept). Withheld: every file of drawn questions and returns, which
is private session text, and the files the drawing wrote.

### review

Published: the round, cost, growth and outcome scripts and outputs; the
drawn samples, the classing key and sheet, the hand passes, the
breaker's marks and grades; the blind readers' sheets and agreement;
the full text of the sampled saved reviews, which is public. Changed:
local paths in review text replaced. Withheld: the table of the
owner's messages that mention review (private message text), and the
outside reader's run log.

### delivery

Published: the class sheet and its weighing, the player sample, the
sittings table, the blind sample, key and readers' sheets, and the
breaker's bounds and agreement. Changed: `attack/timeline.tsv` (times
cut to the day, session ids emptied, private quotations withheld).
Withheld: the release-mention search's output and the session lists
(private session text and ids), and the per-commit unit table, which
the private weighing writes. The weekly table by model is withheld: it
is built from the private session records.

### trade

Published: the sampling, split and volume scripts and summaries, the
surface and prose counts, the brief sizes, the playbook sheets, and the
breaker's and reviser's checks. Changed: `intervene.txt` (the
per-message lines, with times and sessions, removed; counts kept).
Withheld: the case's working paper (`case.md`), the reading-path tables
(session ids and titles), and the split's window tables. The weekly
owner-hours table is withheld: it is built from the private session
records.

### self-study

Published: the predictions, the table of studies, the looks sheet, the
cost, hour, follow-through, repeat and step scripts with their sheets
and tallies. Changed: `studies.md` (the owner's reactions and private
quotations withheld, session ids and clock times removed),
`attack/looks.tsv` (private quotations withheld), `cost/cost.tsv`
(session ids emptied), and `attack/first_answers.py` (a private name in
one string removed). Withheld: the first answers and openers the
first-answer script extracts (private session text), and the views of
private sessions.

### synthesis

The cross-reading of the seven cases that chapters 8 and 9 rest on:
`cross-reading.md`, `corrections.md`, `consistency.md`,
`revision-08-09.md`, the hand tallies (`verdict-tally.tsv`,
`surprise-tally.tsv`, `flag-tally.tsv`, `prior-vs-verdict.txt`) and
`scripts/tally.py`, which counts them; and
`reports/outward-verified.tsv`, the check of each outside source the
chapters cite. These files were written by agents that had read the
private sessions, so each quotation in them was checked: one that
appears neither in a chapter, nor in the owner's interview beside the
chapters, nor in the public repository reads `[withheld]` (two did).
Times of day are replaced by `[time]` and session ids removed. In
`cross-reading.md`, a bracketed correction is added at the two places
that describe the owner's messages using the word "stakeholder": the
count was re-read during the revision of chapters 8 and 9 and found
not to support that description (`revision-08-09.md`, section E), and
nothing printed rests on it. Its closing list of private details kept
out of print is itself withheld. Withheld whole: the script that
counted those messages and its output, the script that counts how
often the owner took a recommended option (it reads the private
index), two scripts that only reflow text, the cross-reader's notes
before the conjectures, and the working folders of the revision. Each
case's `revision.md`, which chapter 8 cites for the outside reader's
tallies, is a working paper and is withheld; `revision-08-09.md`,
section A, restates those tallies.

### shared

Tables built from the public repository and its GitHub record that a
published script reads or a chapter cites, each under 400 KB, and the
builders of those that are larger. `github/runs.tsv` and
`github/seats.tsv` are the repository's run and seat ledgers as
tables; game account names in them are removed.

## Why the session logs are not published

The working sessions are conversations between the owner and his
agents. They hold his messages, his times of day and the agents'
answers to him, which are his private record, not the project's. The
study measured them and publishes the counts; the chapters quote from
them only where a quotation carries the point, and those quotations
appear in the chapters themselves.
