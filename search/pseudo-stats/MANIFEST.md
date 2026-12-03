# Evidence manifest — pseudo-stats

Every capture this track reads, with what it is and how it was obtained
(index rule 4). `raw/` is local only and described here; `data/` is
committed. The first pass read no capture of its own: its inputs are
other tracks', named in the README's provenance. Access method:
`browser` (`SURFACES.md`, the trade site's rows; C79).

## How a search is captured

The procedure is the site-sitting skill (`.claude/skills/site-sitting/SKILL.md`):
the searches are `data/search-sheet.csv`, a person opens each link, a sitting
is recorded and split by `tools/trade-split.py`. The pages a sitting is
run from, `raw/sitting/`, are the sheet's links laid out by
`tools/trade-pages.py`: written again from the sheet at any time, and no
capture. Every capture file the splitter writes under `raw/searches/` is
recorded with its sha256 in `data/raw-searches.sha256` (`tools/sources.py`),
which a restore is checked against (`shasum -a 256 -c` in the directory);
the recordings below are listed here.

A fetch response carries seller accounts and whisper tokens: `raw/`
only, never `data/`. What is committed is an extract, scrubbed, its
guard refusing seller data as `trade-query/scripts/fetch-census.py`'s
does.

## The captures

The pilot, 2026-09-26, 18:28–18:31 US Central, by the owner, from the links
of `spikes/rust-playground/search/pseudo-stats/data/search-sheet.csv` at `d18fa6dd`, Standard league, PC realm. No request
body was saved: the link holds the query, and the search response returns
it.

| File | Bytes | Captured | sha256 |
| --- | --- | --- | --- |
| `raw/searches/p1-fetch.json` | 64883 | 2026-09-26 18:29 | `1c4ce0d5140cf51fa7170113802a74ca1bfc7c1f8b5b34cb4e022357da5c5c65` |
| `raw/searches/p1-search.json` | 7969 | 2026-09-26 18:28 | `5d1ed7c167f96d68364184961c21d21db7a8a8880453e667861377f7ba4a6fba` |
| `raw/searches/p2-fetch.json` | 69252 | 2026-09-26 18:31 | `9922f9e3df50c565a671bd6041c7c822aca47bac5735f98704f3c0e34e4afe77` |
| `raw/searches/p2-search.json` | 7961 | 2026-09-26 18:31 | `2e3622508623b928ba00e825b97cbe676b100f8f511cd976377b3974fcc16e7a` |

The checks, 2026-09-26, 19:08–19:11 US Central, by the owner, from the links
of `spikes/rust-playground/search/pseudo-stats/data/search-sheet.csv` at `9166e88b`. c1 found nothing, so it has no fetch:
the file is empty.

| File | Bytes | Captured | sha256 |
| --- | --- | --- | --- |
| `raw/searches/c1-fetch.json` | 0 | 2026-09-26 19:08 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `raw/searches/c1-search.json` | 454 | 2026-09-26 19:08 | `49eddcf0d41ea007320846d97e0a3f25fa3d219e799e89b1ca2825cc0236c3d2` |
| `raw/searches/c2-fetch.json` | 84461 | 2026-09-26 19:09 | `eab9818dcc358a7036722be9b45b780ff70a2ade9f12a79be4e0508939068acd` |
| `raw/searches/c2-search.json` | 8059 | 2026-09-26 19:09 | `5611d7eaf63d727ac5dcaed2f6f84ae361b7906016e218479a45e2cdb93aa692` |
| `raw/searches/c3-fetch.json` | 80584 | 2026-09-26 19:10 | `25261cc007e32c8e1845b3865164f33c92a59c5d06a813024fec13a0f29e8f10` |
| `raw/searches/c3-search.json` | 8078 | 2026-09-26 19:09 | `1963bf1ec60fcc698bcabeea59ed3dcce812a11621eba447628ee5bb10de4a50` |
| `raw/searches/c4-fetch.json` | 94694 | 2026-09-26 19:10 | `750c088cf8b9756204f76aa960e1b9e2f916eebc9a0a3265335733b8de925216` |
| `raw/searches/c4-search.json` | 8140 | 2026-09-26 19:10 | `ef387078c06942545f0914f7f1726ea7b85dd0ff47888c6ea59bab05d2c31dff` |
| `raw/searches/c5-fetch.json` | 103443 | 2026-09-26 19:11 | `2876878489f4f4752cfca6a78aeeb72757b6ed3130cca4913eae3e46878551cf` |
| `raw/searches/c5-search.json` | 7948 | 2026-09-26 19:11 | `36f14d1221c20a644b543e66dc53d43fdcee3bb40021bae4163c042c0bfa7d6a` |
| `raw/searches/c6-fetch.json` | 124471 | 2026-09-26 19:11 | `4e6f2c92bd1ec7948648523f6664f6687c6b108fb2ba346316c553a6be63a3e4` |
| `raw/searches/c6-search.json` | 7980 | 2026-09-26 19:11 | `78d27ea9fa2e8fc27e13a3444e873ff489b1024972a233acdc12e46b5faf4a0a` |

Round two, 2026-09-26, 19:41–19:44 US Central (2026-09-27 00:41–00:44 UTC), by
the owner, from the links of `spikes/rust-playground/search/pseudo-stats/data/search-sheet.csv` at `dbbdd35f`: one
recording of 26 searches, exported sanitized. It holds no response body in any
of its 2,260 entries and no cookie; its shape is `data/recording-shape.csv`.

| File | Bytes | Captured | sha256 |
| --- | --- | --- | --- |
| `raw/searches/d-searches.har` | 15439357 | 2026-09-26 19:45 | `f4ab149a29aed66e85095546b1043520a136fb55aa1f878687a9c9aeb8a9baa4` |
| `raw/searches/www.pathofexile.com.har` | 114023184 | 2026-09-26 19:57 | `5555bf4a73215d32103d002fe674016b686fdeb21be24af66ed4a018c52112b6` |

The second is the same sitting exported again with its content: the same
2,260 entries and the same 26 searches, 00:41:17–00:44:32 UTC, every body held,
no cookie. `tools/trade-split.py --write` wrote its 46 captures,
`raw/searches/d01-search.json` to `b2-fetch.json`, each named by the row its
query answers; they are the recording's bytes and are not listed apart.

Round three, 2026-09-26, 20:32–20:58 US Central (2026-09-27 01:32–01:58 UTC),
by the owner, from the links of `spikes/rust-playground/search/pseudo-stats/data/search-sheet.csv` at `ecd682e2`: one
recording of 107 searches, exported with its content, no cookie. The bodies of
its first fifteen searches (e001–e015) were gone from the browser by the
export; two searches were refused, status 400, "Query is too complex" (e047,
e051). `tools/trade-split.py --write` wrote the 90 others' captures.

| File | Bytes | Captured | sha256 |
| --- | --- | --- | --- |
| `raw/searches/www.pathofexile.com-2.har` | 397205793 | 2026-09-26 20:58 | `96965cf10fef27380b7142852133fbe7def44e4159ef49e8b80bb28b099e660b` |

Round three's first fifteen again, and round four, 2026-09-26, by the owner,
from the links of `spikes/rust-playground/search/pseudo-stats/data/search-sheet.csv` at `41ed6467`: four recordings, each
exported with its content, every body held, no cookie. The third holds
e001–e015, the fourth f001–f025, the fifth f026–f050 with f050 asked twice
(other results the second time; the first is kept), the sixth f051–f073.

| File | Bytes | Captured | sha256 |
| --- | --- | --- | --- |
| `raw/searches/www.pathofexile.com-3.har` | 66052352 | 2026-09-26 21:21 | `5bdb57e760557d17282b944556d6e1db4642a1835ac2d712cf3e77bffeb5774e` |
| `raw/searches/www.pathofexile.com-4.har` | 113918168 | 2026-09-26 21:32 | `51dbf7af58c9ced57292fe1d28bd510935719e02ee804d6e02921467e70a1305` |
| `raw/searches/www.pathofexile.com-5.har` | 116803803 | 2026-09-26 21:35 | `7a5cb7bd0150f2385389bd5a95090d0962fd2e809cdd5e7c0df74e696fb74789` |
| `raw/searches/www.pathofexile.com-6.har` | 104354088 | 2026-09-26 21:42 | `69969e36e4ed9aa7d0fda5243c3d5808fcef668e25046adff05b71d6242b6e40` |

Round five (the plan's step 9c2), 2026-09-27, 09:48–09:55 US Central
(14:48–14:55 UTC), by the owner, from the links of `spikes/rust-playground/search/pseudo-stats/data/search-sheet.csv` at
`01eb4b7a`: two recordings, each exported with its content, every body held,
no cookie. The seventh holds g001–g025, the eighth g026–g044 and R1.
`tools/trade-split.py --write` wrote their 72 captures.

| File | Bytes | Captured | sha256 |
| --- | --- | --- | --- |
| `raw/searches/www.pathofexile.com-7.har` | 112588130 | 2026-09-27 09:51 | `595cf19c879fcf6a131ce13038c44f599ac4d27d9d72240ae3993073f432030e` |
| `raw/searches/www.pathofexile.com-8.har` | 87933411 | 2026-09-27 09:55 | `cf39b195ede7a2a8fc40e210457d75cc15b515c018631ba951556162530cd551` |

Round six (step 9c2), 2026-09-27, 10:39–10:50 US Central (15:39–15:50 UTC), by
the owner, from the links of `spikes/rust-playground/search/pseudo-stats/data/search-sheet.csv` at `b22dccbe`: three
recordings, each exported with its content, every body held, no cookie. The
ninth holds h001–h025, the tenth h026–h050, the eleventh h051–h053.
`tools/trade-split.py --write` wrote their 77 captures.

| File | Bytes | Captured | sha256 |
| --- | --- | --- | --- |
| `raw/searches/www.pathofexile.com-9.har` | 105630881 | 2026-09-27 10:44 | `3d833ead046947d4bdf50e27aa4e3f1b9cf07f4f5bf4d948dc6bcf17bdec5881` |
| `raw/searches/www.pathofexile.com-10.har` | 105049007 | 2026-09-27 10:49 | `993205fe9a03e09a5f0efaaad56e0e0a5089e2ee9bc107a49142bc4ee5c8d56f` |
| `raw/searches/www.pathofexile.com-11.har` | 14815306 | 2026-09-27 10:51 | `5f88ec3362c8be8493558ada4d4f5369a5721851702a9b355feba43d5e3cf3ef` |

Round i (before step 9d), 2026-10-01, 09:07–09:08 US Central (14:07–14:08 UTC),
by the owner, from the links of `spikes/rust-playground/search/pseudo-stats/data/search-sheet.csv` at `cb77add0`: one
recording, exported with its content, every body held, no cookie, eight of the
round's nine searches — i07, the mutant of i06, was not opened. Four of the
eight were refused by the splitter until it read an empty stats group as no
group (the site-sitting skill's traps). `tools/trade-split.py --write` wrote
their 13 captures.

| File | Bytes | Captured | sha256 |
| --- | --- | --- | --- |
| `raw/searches/www.pathofexile.com-12.har` | 36813523 | 2026-10-01 09:08 | `fc9a2e69e19ef235615f077eea883ecb98001af741d37c12576eada20214938e` |

Round i's last search and round j's first page, 2026-10-01, by the owner, from
the links of `spikes/rust-playground/search/pseudo-stats/data/search-sheet.csv` at `73ab88ce`: two recordings, each
exported with its content, every body held, no cookie, nothing refused. The
thirteenth holds i07 alone, 16:52 US Central (21:52 UTC); the fourteenth holds
j01–j25, 18:22–18:26 US Central (23:22–23:26 UTC). Round j's second page,
j26–j38, was not sat. `tools/trade-split.py --write` wrote their 46 captures.

| File | Bytes | Captured | sha256 |
| --- | --- | --- | --- |
| `raw/searches/www.pathofexile.com-13.har` | 7347068 | 2026-10-01 16:52 | `f2d660372d86d4773e9a633c7b1c50013b8f97abb68986e3e62e97bf4aa9971a` |
| `raw/searches/www.pathofexile.com-14.har` | 106648602 | 2026-10-01 18:26 | `10539698d431a8cc6ec7b02df0f1b5800c642c4d9dfbcbffc5223d02cdd03ec5` |

Round j's last page, 2026-10-01, 18:34–18:37 US Central (23:34–23:37 UTC), by
the owner, from the links of `spikes/rust-playground/search/pseudo-stats/data/search-sheet.csv` at `763735c1`: one
recording, exported with its content, every body held, no cookie, nothing
refused: j26–j40, the round's last fifteen. `tools/trade-split.py --write`
wrote their 24 captures.

| File | Bytes | Captured | sha256 |
| --- | --- | --- | --- |
| `raw/searches/www.pathofexile.com-15.har` | 64578012 | 2026-10-01 18:37 | `719b573a204c01538cfd6e88b716de21dd7679d2171755c394f8321057c96573` |

Round k, 2026-10-04 to 2026-10-05, 16:56 to 21:47 US Central (21:56 to 02:47
UTC), by the owner, from the links of `spikes/rust-playground/search/pseudo-stats/data/search-sheet.csv` at `726362fc`,
over several sittings: saved not as one recording but as one HAR fragment per
call, 615 files, each named by its search and its kind
(`k001_<time>-search.json`, `-fetch.json`), under `raw/searches/k-fragments/`
— the splitter reads the folder as one recording in the order of its calls.
Every body held, no cookie, nothing refused, all 363 searches. Four re-asked
round j's queries (k022, k029, k094, k131 — j05, j02, j36, j38) and are kept
under their own names, the splitter naming a repeated query for the first row
without a capture. `tools/trade-split.py --write` wrote their 615 captures.

| File | Bytes | Captured | sha256 |
| --- | --- | --- | --- |
| `raw/searches/k-fragments/` (615 files; the hash is of the sorted files' sha256s, one a line) | 6121549 | 2026-10-04 16:56 – 2026-10-05 21:47 | `ff4cb5940b2bae2c581998bac88281c5e1089930587938ace78acbe35eb1d04e` |

Round l, 2026-10-04, 21:57 to 22:35 US Central (2026-10-05 02:57 to 03:35 UTC),
by the owner, from the links of `spikes/rust-playground/search/pseudo-stats/data/search-sheet.csv` at `b98d98e1`, saved as
round k was: one HAR fragment per call, 190 files under
`raw/searches/l-fragments/`. Every body held, no cookie, nothing refused, all
111 searches. `tools/trade-split.py --write` wrote their 190 captures.

| File | Bytes | Captured | sha256 |
| --- | --- | --- | --- |
| `raw/searches/l-fragments/` (190 files; the hash is of the sorted files' sha256s, one a line) | 2439438 | 2026-10-04 21:57 – 22:35 | `487a376cd8cfa53b090f0f6bad01d140eb9d312a73b3e6e6e6f89d50aa1dfc22` |

Round m, 2026-10-07, 19:08 to 19:10 US Central (2026-10-08 00:08 to 00:10 UTC),
by the owner, from the links of `data/search-sheet.csv` as the commit that adds
this row holds it, saved as round l was: one fragment per call, 14 files under
`raw/searches/m-fragments/`. Every body held, no cookie, nothing refused, all
8 searches. `tools/trade-split.py --write` wrote their 14 captures.

| File | Bytes | Captured | sha256 |
| --- | --- | --- | --- |
| `raw/searches/m-fragments/` (14 files; the hash is of the sorted files' sha256s, one a line) | 160454 | 2026-10-07 19:08 – 19:10 | `c6fdeb8a8cdccc0010596d0b5f900365c63adb13f743e40bb17cef09abe07bc1` |

Round n, 2026-10-08, 02:40 to 02:44 US Central (2026-10-08 07:40 to 07:44 UTC),
by the owner, from the links of `spikes/rust-playground/search/pseudo-stats/data/search-sheet.csv` at `2b86eef4`, saved as
round m was: one fragment per call, 38 files under
`raw/searches/n-fragments/`. Every body held, no cookie, nothing refused, all
23 searches. `tools/trade-split.py --write` wrote their 38 captures.

| File | Bytes | Captured | sha256 |
| --- | --- | --- | --- |
| `raw/searches/n-fragments/` (38 files; the hash is of the sorted files' sha256s, one a line) | 796626 | 2026-10-08 02:40 – 02:44 | `29de9910d6c87fb601c7d736b1f680e4226a4d8e28b0dc3ff84b1fffebd71fbe` |

Rounds t, u and v (the trade import, step 7 of `search/TRADE-PLAN.md` at `77666ea4`), then
round w, 2026-10-16, 12:35 to 13:50 by the machine's clock, US Eastern (16:35 to
17:50 UTC), by the owner, from the links of `search/pseudo-stats/data/search-sheet.csv` at
`7032f767` (round t) and `e062401e` (rounds u and v), and round w at `6af5b846`
in the hour after, four of its searches in the challenge league `Allflame`;
saved as round m was, one fragment per call. Every body held, no cookie; all
286 searches answered. `tools/trade-split.py --write` wrote their captures; it
refused a second answer to t36, opened twice 33 s apart, the first kept. Five
fetches it then called no search's are their searches', the three Maven's
Invitation searches (u025, v092, v093; 4,811 listed each): the site sent a
null for every listing asked (the splitter's fix after the outside review of
step 7). After the review of `606b4a17` a capture is written whole, so those
five pages were written beside their searches, as the site sent them
(`u025-fetch.json`, `v092-fetch.json` to `-fetch-3.json`, `v093-fetch.json`,
62 bytes each); the one reader of a capture counts their 50 listings and
reads no item. u059 matched its row once a key sent null was read as a key
not sent (`tools/trade_query.py`).

| File | Bytes | Captured | sha256 |
| --- | --- | --- | --- |
| `raw/searches/t-fragments/` (108 files; the hash is of the sorted files' sha256s, one a line) | 2237053 | 2026-10-16 16:35 – 16:52 UTC | `ac29fcf7a8a596e472b6d8c86fd44fe5aa4891943355bac495a6dac457345acb` |
| `raw/searches/u-fragments/` (210 files; as above) | 4418033 | 2026-10-16 16:54 – 17:16 UTC | `fb995bd84cb4deb611f4435941388aeb781144e0a016230e83038246715e79fc` |
| `raw/searches/v-fragments/` (216 files; as above) | 5140491 | 2026-10-16 17:16 – 17:39 UTC | `41240f6a38be7430545cab109f2c17faf8d9b6cdf41466daffc8599e48237a0e` |
| `raw/searches/w-fragments/` (19 files; as above) | 216823 | 2026-10-16 17:47 – 17:50 UTC | `5940ad308653cbe61c9c3a6fc5116d844f4661edb9fe6755b7883fd60d44fa50` |

Round x (note 38 at `16bba23e`, step 5: the questions the trade seat queued), 2026-10-18,
14:45 to 15:02 US Central (19:45 to 20:02 UTC), by the owner, from the links of
`search/pseudo-stats/data/search-sheet.csv` at `48751e67` (x01–x12) and as the commit that adds this
row holds it (x13–x18, the same day's repair), one in the challenge league
`Allflame`; saved as round w was, one fragment per call. Every body held, no
cookie; all 18 searches answered. `tools/trade-split.py --write` wrote their
captures in three passes; it refused a second answer to x16, opened twice 17 s
apart, the first kept.

| File | Bytes | Captured | sha256 |
| --- | --- | --- | --- |
| `raw/searches/x-fragments/` (31 files; as above) | 570784 | 2026-10-18 19:45 – 20:02 UTC | `6b21639158b76f06c4104db31b35a6d6498b6c2815c7616cf0e827d752c58d9a` |

Rounds y, z and za (#33, #34, #150; the step that lands them, #282), the evening of
2026-11-17 by the owner, 03:59 to 04:28 UTC on 2026-11-18 by the recorder's names, from the links of
`search/pseudo-stats/data/search-sheet.csv` at `5e536edc` (round y), `c14977b6`
(round z, in the league `Covens`) and `377b859e` (round za, the repairs composed
that night from the counts); saved by `tools/sitting-recorder`, one file per
call, in `~/Downloads/acq-sitting`, copied here a round to a folder. No cookie;
32 searches answered. The site refused two as searches, y17 and y19, and no
file holds them: the owner, 2026-11-17, "y17 and y19 returned a ggg error about
an invalid search, so nothing was saved". `tools/trade-split.py --write` wrote
31 captures; it refused a second answer to y10, opened twice 21 s apart with
other results, the first kept. The most the sitting used of the site's search
limit: 4 of 15 in 60 s, 11 of 60 in 300 s.

| File | Bytes | Captured | sha256 |
| --- | --- | --- | --- |
| `raw/searches/y-fragments/` (33 files; as above) | 508382 | 2026-11-18 03:59 – 04:12 UTC | `70d7499a8a40c84df54cb0691fdb1159b0fd0486d2255ede4f2ea77b065fb27e` |
| `raw/searches/z-fragments/` (16 files; as above) | 270079 | 2026-11-18 04:13 – 04:17 UTC | `b7ea6a5cf715f9ac588a22840ac4153509b721092303f1698fa91aecb3bf8a3d` |
| `raw/searches/za-fragments/` (4 files; as above) | 45063 | 2026-11-18 04:28 UTC | `9018311893d5a2b6364ec08428ac0741ecb8db9c84311243c02da13cd9eb48e1` |

Rounds zb and zc (#185, abyssal sockets; the step that lands them,
4-full-1-form-abyssal), the afternoon of 2026-11-23 by the owner, 22:01 to
22:17 UTC by the recorder's names, from the links of
`search/pseudo-stats/data/search-sheet.csv` at `9594b66a` (round zb) and
`48bcfa0e` (round zc, the repairs composed that afternoon from the counts);
saved by `tools/sitting-recorder`, one file per call, in
`~/Downloads/acq-sitting` beside rounds y, z and za, copied here a round to a
folder. No cookie; 17 searches answered, 13 with a fetch of ten items.
`tools/trade-split.py --write` over the whole folder wrote the 17 captures;
it refused y10's second answer again, as on 2026-11-17, the first kept. The
most the sitting used of the site's search limit, read over its own files: 3
of 15 in 60 s, 10 of 60 in 300 s.

| File | Bytes | Captured | sha256 |
| --- | --- | --- | --- |
| `raw/searches/zb-fragments/` (24 files; as above) | 386128 | 2026-11-23 22:01 – 22:09 UTC | `c35e62ff61ca50cab596a78d579eaf3e53e7ecf835cf3191b6a1a754aaf78ff6` |
| `raw/searches/zc-fragments/` (6 files; as above) | 112479 | 2026-11-23 22:16 – 22:17 UTC | `c507299b909f45f61511e719100f7a9bd7fac276fa42f48321c13c4bd88df53c` |

Round zd (#303, a search's link back to the site; the step that lands it,
4-full-1-form-link), the evening of 2026-11-23 by the owner, 00:33 to 00:35
UTC on 2026-11-24 by the recorder's names, from the links of
`search/pseudo-stats/data/search-sheet.csv` at `6d82a1c6`, each composed by
the sheet otherwise than the site would; saved by `tools/sitting-recorder`
in `~/Downloads/acq-sitting`, copied here. No cookie; 8 searches answered,
each with a fetch of ten items and its total at the cap.
`tools/trade-split.py --write` wrote zd01 to zd05; it refused zd06 to zd08
as no row's, the page having posted a `status` their rows lack, so they are
read from the recorder's files (T40) and their rows stay without a capture.
The most the sitting used of the site's search limit, read over its own
files: 4 of 15 in 60 s, 8 of 60 in 300 s.

| File | Bytes | Captured | sha256 |
| --- | --- | --- | --- |
| `raw/searches/zd-fragments/` (16 files; as above) | 313796 | 2026-11-24 00:33 – 00:35 UTC | `c2afcd52aee173d55229c358ba2512faf64df816099aa95f63a2766a71455e0b` |

Round ze (#315, the abyssal stat under a bound; the step that lands it,
seat-web-form-stat-bound), the evening of 2026-11-23 by the owner, 02:53
UTC on 2026-11-24 by the recorder's names, from the links of
`search/pseudo-stats/data/search-sheet.csv` at `a681ca7d`; saved by
`tools/sitting-recorder` in `~/Downloads/acq-sitting`, copied here. No
cookie; 4 searches answered: ze01, ze03 and ze04 each with a fetch of ten
items and its total at the cap, ze02 none (total 0), the answer expected
beside ze01's of the same minute. `tools/trade-split.py --write` wrote
all four (T42). The most the site's headers counted of its search limit:
4 of 15 in 60 s and 9 of 60 in 300 s (the address's count, which holds
searches beyond the round's four).

| File | Bytes | Captured | sha256 |
| --- | --- | --- | --- |
| `raw/searches/ze-fragments/` (7 files; as above) | 136429 | 2026-11-24 02:53 UTC | `ec88a019b4b42911ecec72514ba39b0852f8ed4f21c2d90f08f81357494770af` |

Rounds zf and zg (#309, #34, #318, #33; zg the repair of zf's bounds of
0, composed from its counts the same evening), the evening of
2026-11-24 by the owner, 02:34 – 03:03 UTC on 2026-11-25 by the
recorder's names, from the links of
`search/pseudo-stats/data/search-sheet.csv` at `712188f3`; saved by
`tools/sitting-recorder` in `~/Downloads/acq-sitting`, copied here. No
cookie; 23 searches answered, 16 with a fetch: zf05, zf07, zf15, zf18,
zf20, zg01 and zg03 found none, each beside its control finding items.
`tools/trade-split.py --write` wrote all 23 (T43 to T46, T48). One more
search in the directory, at 02:13 UTC, made from a link the pages
composed, is no row of the sheet (total 144): the splitter refuses it
and it is kept here unread. y17 and y19, opened again with the recorder
on, were refused by the page before any search was sent, so nothing was
saved (T47). The most the site's headers counted of its search limit:
4 of 15 in 60 s and 8 of 60 in 300 s (the address's count).

| File | Bytes | Captured | sha256 |
| --- | --- | --- | --- |
| `raw/searches/zf-fragments/` (41 files; as above) | 642077 | 2026-11-25 02:13 – 03:03 UTC | `f1d7fe68a1440a32c4e6af2126ded3060c9999563ced110b288f72a63aef1be0` |

Round zh (#309, #316, #415, #33), the evening of 2026-12-02 by the owner,
02:20 – 02:35 UTC on 2026-12-03 by the recorder's names, from the links of
`search/pseudo-stats/data/search-sheet.csv` at `329e34e9` (six searches
before 02:23 from an earlier writing of the page, each the same query as
a row of `329e34e9`); saved by `tools/sitting-recorder` in `~/Downloads/acq-sitting`,
copied here. The recorder's own `rows.json` predated the round, so its
first six searches are named `unknown_`; the splitter names a capture by
its query and read them all. No cookie; 33 searches answered, 27 rows:
zh10, zh11, zh13, zh14, zh21, zh26 and zh27 found none, each beside its
control finding items. zh01, zh02 and zh08 were answered twice minutes
apart with other listings, and the first of each is kept. `tools/trade-split.py
--write` wrote all 27 (T49 to T53). The most the site's headers counted of
its search limit: 4 of 15 in 60 s and 16 of 60 in 300 s (the address's
count).

| File | Bytes | Captured | sha256 |
| --- | --- | --- | --- |
| `raw/searches/zh-fragments/` (59 files; the hash is of the sorted files' sha256s, one a line) | 1145600 | 2026-12-03 02:20 – 02:35 UTC | `a2dc546d21bb1b7b3743c1d8a1288f1001aee5ee844c878c7567b7cc63d78bd3` |
