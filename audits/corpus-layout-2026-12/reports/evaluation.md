## evaluation: where an ask's time goes, by function, before and after the readings

`roadmap/briefs/layout-5.md`, decision 2: the record this step's
readings are chosen from and read against. "Before" is `7d70305b6`
(row 4k's code: nothing an ask runs has changed since `bf410de79`). One
machine: the owner's MacBook Air (`STEPS.md`'s first paragraph).

### How it was read

As `reports/profile.md` read it: a driver outside the tree loads a world
as `ask-split.rs` loads it and answers one ask again and again, and
`sample` takes the process every millisecond for 12 s, every thread. The
driver is `examples/corpus-bytes.rs`'s nine asks with a loop round
`answer::answer_on` (one worker) or `acquisition_search::answer` (the
crate's choice); it is scratch, kept with the samples, their reports and
the reader that folds a call graph into shares
(`analyze.py`: a function's inclusive share counts a sample once however
deep it recurs) at `~/.cache/acq-investigation/layout-5/profile/`. The
build is the release profile with line tables
(`CARGO_PROFILE_RELEASE_DEBUG=line-tables-only`), into a target of its
own. Shares are of the samples on busy threads; inlined functions are
counted in their callers. The world is a copy of `owner-1000000`
(1,000,002 items, its lines 26 thousand distinct values among 3.2
million occurrences, `reports/census.md` times 23), at
`~/.cache/acq-investigation/layout-5/worlds`. The medians below are the
driver's own over each sampled loop (sampling slows a loop little; the
yardstick's figures are row 4k's).

### Before, at `owner-1000000`

| Ask | one worker, median ms | the crate's choice, median ms | row 4k, the crate's |
| --- | ---: | ---: | ---: |
| `total` | 1,798 | 406 | 392 |
| `pattern` | 366 | 234 | 202 |
| `line` | 285 | 73.4 | 67.9 |
| `sorted` | 290 | 77.8 | 69.7 |
| `facts` | 83.9 | 26.0 | 23.0 |

On the crate's choice every ask spends 98 to 99% of its samples in
`answer::evaluated`, on the workers and the caller's share of the runs:
what is below is the evaluation, on one worker and on ten alike, except
where said.

**`total`** (`pseudo.total_ele_res>=80`: one total of 19 rows, each a
quoted template and `arg1`). On one worker `pseudo::total_of` is 98%:
for each item, for each row, `eval::sum` (93%) reads every line of the
item through the row's group (`Read::item` 86%, `Read::of` 78%). Under
it `group::Asked::parts` is 73%: `group::truth` 39%, the template's
regex (`TextTest::holds`) 18.5%, finding the template's text in its
table (`Tables::str`) 15%, `Mod::reached` 20% (a mod over rows),
allocation about 8%. **A value's**: `Asked::parts` and `Read::of` are a
function of the row's group, its slot and the line, and the line is a
value: 26 thousand distinct lines asked 61 million times (19 rows over
3.2 million occurrences). **The item's**: the loop over rows and lines,
the row's category (`Row::counts_on`) and what the item left unread
(`ItemRef::unread`, 4%).

**`pattern`** (`text~"explo(de|sion)s?"`: one phrase over every
displayed string). On one worker `eval::outcome` is 98%: the walk of
`BodyRef::displayed` and the regex on each row of each string
(`TextTest::holds` 41%, of it `memchr` 31% and the DFA 30%), the splits
of a string into rows and their iterators about 35%, the strings' texts
from their tables 6%. **A value's**: whether the pattern holds on some
row of a string is a function of the string, and every string a phrase
reads is a value of the corpus (a name, a type line, a base, a
property's text, an item level's or a requirement's row, a line's
text). **The item's**: which strings it shows, and its unread
(`eval::unread_for`, 2%). On ten workers the regex's cache pool is a
fifth of the samples (`pthread_mutex_unlock` 10%, `trylock` 3%, the
pool 7%): every call takes a cache from a pool shared by the threads.
That is why the ask gains only 1.6 times from ten workers.

**`line`** (`"# to maximum Life">=90`: one group, a quoted template and
`arg1`). On one worker `group::Asked::of` is 69%: `group::truth` 45%,
the template's text from its table 23%, its regex 16%, the slot read
(`Numbers::slot`, which makes the template's slot table, a `Vec`, at
each call) 10%, `Mod::reached` 14%. It is asked three times a line: for
a witness (`satisfying`), for what is open (`open_on_a_line`, 25%), and
by the selector for what the item has; the together count reads the
selector's sum again (`eval::together`, 6%). **A value's**: all of
`Asked::of`, `Asked::parts` and `Read::of`. **The item's**: the walk of
its lines and its unread.

**`sorted`** (`line`'s query, then by the line's `arg1`). The same as
`line`: `Asked::of` 67%, `open_on_a_line` 24%, `together` 6%. The order
over its 10,332 matches is under 2%.

**`facts`** (`rarity=rare ilvl>=84`). No value is read again: what
takes the time is the item's. `eval::unread_for` is 28% (a `Vec` of
the item's unread reasons, made for each term of each item: allocation
15%), `ItemRef::unread` 18%, `eval::texts` 11% (a `Vec` of the item's
values of the field), `Table::lying_in` 6% (the item's place). It is
under 100 ms on one worker and on ten already, and this step leaves it.

### The readings chosen, largest first

Each is a function of one value and of the ask's own query, found once
in an ask by the worker that asks for it, and read by the value's
number after (the brief's decisions 1, 3 and 5):

1. **What a line adds to a total**: for one total of the query and one
   line, what each of its rows reads of the line (the numbers its slot
   adds, whether one is open, whether the row's selector picks it).
   `total`, 78% and more of its time.
2. **Whether a pattern holds on a displayed string**: for one text
   test and one string. `pattern`, three quarters of its time.
3. **What a line's group makes of a line**: its truth, its selector's,
   and the numbers its slot reads. `line` and `sorted`, about 70% of
   theirs.

### After, at `owner-1000000`

At `b78867c84`, read as the before was read (the same driver, `sample`
and reader, over the same world copy); the samples and their reports
are scratch, outside the tree. The machine was not idle: the load
average's first figure was 2.9 at the start and 4 to 6 through the
evening's other runs, so the medians are this driver's under that load
and the step's figures are row 5's.

| Ask | one worker, median ms | the crate's choice, median ms | before, one / the crate's |
| --- | ---: | ---: | ---: |
| `total` | 99.6 | 37.3 | 1,798 / 406 |
| `pattern` | 107 | 39.0 | 366 / 234 |
| `line` | 90.7 | 27.5 | 285 / 73.4 |
| `sorted` | 92.9 | 33.8 | 290 / 77.8 |
| `facts` | 82.8 | 28.3 | 83.9 / 26.0 |

Shares are of one worker's samples. What is left is the item's: the walk
of what it holds and the readings looked up by number.

**`total`**: `pseudo::total_of` 86%. The first readings of the lines
(`Readings::total_line`'s misses, `pseudo::line_in_total`) are 6%, of
which `Asked::may_hold`, the rows ruled out by the templates that name
a line, is 5%: a row that names none of a line's templates is no longer
asked of it, and `Mod::reached` is gone from the profile. The rest of
`total_of` is the item's: each of its lines looked up in the readings
and added into the rows' buffer, the rows summed, the item's category
and unread (`TotalsTable::unavailable` 3%). Thirty-seven per cent of the
samples fall in a body the linker folded (`<deduplicated_symbol>`),
called from `total_of`; which function it is the samples do not say.
`exact::read_back`, which printed and parsed each item's total for its
comparison (13% at `w1000000`), is one division now.

**`pattern`**: `eval::outcome` 89%. Looking a string up in the readings
(`Readings::pattern`) is 20%, and the regex is 1%. The rest is the
item's: walking its displayed strings (its lines 21%, its properties
15%, `BodyRef::shown` 12%), their texts from the tables (20%), and its
unread (`eval::unread_for` 10%). On ten workers the regex's cache pool
is 3% of the samples (inclusive), where it was a fifth.

**`line`**: `eval::outcome` 46%, of it `Readings::line` 23%. The values
a term resolved to, tallied for the term's route over every item
(`answer::resolved_values`, a `String` made of each), are 27%: an
item's, made afresh for each item, which no reading holds and this step
did not change. `eval::sources_read` 11%, `ItemRef::unread` 6%,
`eval::together` 3.5%; `Asked::of` 1.4%.

**`sorted`**: as `line` (`Readings::line` 23%, the route's values 25%),
and the order over its 10,332 matches 9%.

**`facts`**: unchanged, as the before said: `eval::unread_for` 27%,
`ItemRef::unread` 16%, `eval::texts` 11%, `Table::lying_in` 6%.

### What the readings of an ask hold

Counted at `fde59dc07` (the readings as `b78867c84` left them) by a
scratch `Drop` on `Readings`, which printed each worker's maps at the
end of an ask, and a driver that answered each ask once on one worker
and once on the crate's choice, over the world copies above (the
counter's diff, the driver, its output and the reader that sums it are
scratch, at `~/.cache/acq-investigation/layout-5/bytes/`).
A map's bytes are counted from the map itself:

- **Its buckets**, from `HashMap::capacity`: hashbrown's buckets are a
  power of two and its capacity is seven eighths of them (one less
  than them below eight), so the buckets are the power of two whose
  seven eighths is the capacity. A map that grew by inserts doubles,
  so 50,623 entries sit in 65,536 buckets (capacity 57,344).
- **Its table**: the buckets times an entry's `size_of` and one control
  byte, and a group's width of control bytes more (16 B at most). An
  entry is 40 B for a total's line (its key and a `Vec`), 24 B for a
  pattern on a string and for a group on a line, 48 B for a lower
  bound on a line.
- **Its values' heap**, for `total` alone: each line's `Vec` of rows,
  its `capacity` times 96 B (a row's index and what it reads). No
  other map's value holds a heap.

A record before this one counted each table at twice its buckets
(`roadmap/reviews/layout-5-3526db6b6.md`, its P3); the figures below
are the count above. The crate's choice ran eight workers' readings an
ask; how many entries its workers find between them moves a little
from one answer to the next with how its runs fall to them.

| Ask | World | one worker: entries, MB | the crate's: entries in all, MB in all (a worker, most) |
| --- | --- | ---: | ---: |
| `total` | `owner-1000000` | 26,202, 1.54 | 200,523, 12.3 (1.54) |
| `total` | `w1000000` | 113,632, 5.79 | 395,379, **24.5** (3.07) |
| `line` | `owner-1000000` | 30,852, 1.22 | 234,453, 9.77 (1.22) |
| `line` | `w1000000` | 134,503, 4.88 | 481,367, 22.8 (4.08) |
| `sorted` | `owner-1000000` | 30,852, 1.22 | 236,827, 9.77 (1.22) |
| `sorted` | `w1000000` | 134,503, 4.88 | 485,364, 19.5 (2.44) |
| `pattern` | `owner-1000000` | 50,623, 1.64 | 381,157, 13.1 (1.64) |
| `pattern` | `w1000000` | 106,734, 3.28 | 413,913, 13.1 (1.64) |

The heaviest is `total` at `w1000000` on the crate's workers: 24.5 MB
in all while it answers, 3.0 MB of it the rows' heap, each worker
holding most of the 113,632 distinct lines its runs met. On one worker
the heaviest is the same ask's 5.79 MB. `facts` holds none. Every
reading dies with its ask (decision 3).
