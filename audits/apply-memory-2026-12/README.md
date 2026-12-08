# Apply memory: the measurement, 2026-12-08

The measurement of `roadmap/briefs/apply-memory.md` (#461): the
daemon's resident memory through one large apply, after a finished
job's outcome leaves memory once its row is written whole.

## The commands and the commit built

```sh
cargo build --workspace --release
python3 -I audits/simpler-daemon-2026-12/memory-run.py 300 <a new folder>
python3 -I audits/simpler-daemon-2026-12/memory-run.py 1000 <a new folder>
python3 -I audits/simpler-daemon-2026-12/memory-run.py 3000 <a new folder>
python3 -I audits/simpler-daemon-2026-12/memory-run.py 1000 <a new folder> 100
python3 -I audits/simpler-daemon-2026-12/memory-run.py 1000 <a new folder> 1 30
python3 -I audits/apply-memory-2026-12/readings.py
```

The build is of `66d1a56c`. Its code is `5bcd093c`'s:
`git diff --stat 5bcd093c 66d1a56c` names one file,
`roadmap/reviews/apply-memory-fixes-5bcd093c.md`. The first four runs
are the audit's four, with its script as it stood at that commit. The
fifth gives the script its fourth argument, added for this run and
committed with this record: before its first `acq status`, the script
waits until the daemon's log says the apply ended (read from the file,
never asked of the daemon), then 30 seconds more. Without the argument
the script runs as before. The machine ran nothing else while the runs
sampled. The one exception was a single read of the run log and the
process list during the control run.

Each run's world was a new folder, and every run counts: its report
shows every child landed with a 200, every apply succeeded, and
`every_child_succeeded` true. In `memory/`, each run's report
(`<run>.json`, the scratch path in `world` dropped) and its samples one
a second (`<run>.tsv`) are named as the audit names its own. Beside
them, `<run>.end.tsv` holds every sample, four a second, from a minute
before the last child landed to the run's end, timed from the submit.
The fifth run is `1000-status-held-30s`. `readings.py` prints every
reading below from these files alone.

## The table

Resident memory of the daemon, in kB. Each cell is this run's reading,
then the issue's figure from `audits/simpler-daemon-2026-12/memory/`.

| children | idle | sampled peak | `vm_hwm_kb` | a minute after the apply ended | growth a child |
| --- | --- | --- | --- | --- | --- |
| 300 | 11,132 / 11,204 | 16,652 / 48,092 | 16,652 / 48,092 | 16,652 / 48,092 | 18.4 / 123.0 |
| 1,000 | 11,192 / 11,060 | 20,224 / 125,536 | 20,224 / 125,536 | 20,224 / 125,536 | 9.0 / 114.5 |
| 3,000 | 11,080 / 11,068 | 28,432 / 342,080 | 29,432 / 342,448 | 28,360 / 342,080 | 5.8 / 110.3 |
| 1,000, as 100 applies of ten | 11,160 / 11,096 | 19,364 / 21,368 | 19,364 / 21,368 | 19,364 / 21,368 | 8.2 / 10.3 |

The sampled peak is the highest of the four-a-second samples.
`vm_hwm_kb` is the kernel's high-water mark at the last sample, so it
also counts a peak that fell between samples. Growth a child is the
sampled peak less idle, over the children, as the issue has it.

## The tolerance

The brief named it before the first run: the 3,000 run's `vm_hwm_kb` is
at most the same session's control's plus 10,000 kB. It was not met:
the 3,000 run's `vm_hwm_kb` is 29,432 kB, the control's is 19,364 kB,
and 19,364 + 10,000 is 29,364 kB. The run is over by 68 kB.

## What the samples show

**Growth per landed child.** A least-squares line of resident memory
on the children landed, over the one-a-second samples with some
children landed and not all, has these slopes:
- 8.32 kB a child at 300;
- 0.80 kB a child at 1,000;
- 0.25 kB a child at 3,000;
- 0.94 kB a child for the control.

The issue's runs gave 114.0, 107.2 and 106.2 kB.

**The high-water mark through the apply.** This is `VmHWM` at the last
sample before the last child landed. The parent ends after its last
child, within the same second by its row.

| run | through the apply | the whole run |
| --- | --- | --- |
| 300 | 16,628 | 16,652 |
| 1,000 | 19,560 | 20,224 |
| 3,000 | 28,432 | 29,432 |
| control | 19,364 | 19,364 |
| 1,000, status held 30 s | 19,512 | 20,716 |

**The step after the end.** These are the samples after the last child
landed at which the resident memory or the high-water mark changed,
in kB, timed from the landing (`readings.py`):
- **300:** 16,628 to 16,652 by +0.13 s, and no change after.
- **1,000:** 19,560 to 19,728 by +0.13 s, then 20,224 at +0.88 s, and
  no change after.
- **3,000:** by +0.13 s the high-water mark is 29,432, 1,000 above the
  last sample before the landing. The resident memory reads 28,360,
  72 below it, and does not change again. That 1,000 kB was held
  between two samples and given back before the next.
- **The control:** no change after the last child landed.
- **The fifth run:** 1,000 children with the first status call held
  back. The script read the apply's end in the daemon's log
  463.21 s after the submit and made its first `acq status` at
  493.21 s, 30.90 s after the last child landed. Memory went from
  19,512 to 20,228 by +0.12 s, then did not change until +30.95 s,
  when it went to 20,716 (+488), and did not change again.

So the step has two parts:
- **At the end itself:** it comes within a quarter of a second of the
  last child's landing, in every run but the control. It was +24 kB at
  300, +168 at 1,000 and +716 in the fifth run, and at 3,000 a 1,000 kB
  high-water mark with nothing kept.
- **At the first status call:** in the 1,000 run it came at +0.88 s,
  +496 kB. That is where the script makes its first `acq status`, after
  its one-second poll of the journal. In the fifth run the call was
  moved to +30.90 s, and the same step, +488 kB, moved with it to
  +30.95 s.

At 3,000 neither part is kept in the resident memory.

What the samples do not explain:
- why the part at the end differs between two runs of 1,000 (+168 and
  +716);
- why the 3,000 run keeps no step at its status call;
- why the 300 run's slope is ten times the others'.

The control has grown 7,316 of its 8,204 kB by 30 s after the submit
(`memory/1000-as-100-applies.tsv`). A 300 run lasts 133 s, so its fit
weighs that early growth most. That is a reading of the samples, and
no run tested it.

## The first reading

The same four commands ran on a release build of `8e0920d8`, the
step's first code commit. This record supersedes them, for a later
commit of the same step. Those samples were not kept in the tree.

| children | idle | sampled peak | `vm_hwm_kb` | a minute after the apply ended | growth a child |
| --- | --- | --- | --- | --- | --- |
| 300 | 11,188 | 16,692 | 16,692 | 16,692 | 18.3 |
| 1,000 | 11,316 | 20,924 | 20,924 | 20,924 | 9.6 |
| 3,000 | 11,328 | 31,188 | 31,188 | 31,188 | 6.6 |
| 1,000, as 100 applies of ten | 11,248 | 20,072 | 20,072 | 20,072 | 8.8 |

Every run there counted too. Against the same tolerance, its 3,000 run
read 31,188 kB against 20,072 + 10,000 = 30,072 kB, over by 1,116 kB.
