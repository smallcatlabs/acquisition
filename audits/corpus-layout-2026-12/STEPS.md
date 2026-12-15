# The corpus layout's steps, measured: a row a step

The yardstick `roadmap/briefs/corpus-layout-design.md` (decisions 10
and 11) judges each step of the layout by: one table, a row a step and
a line a world in it, each line cut by
`audits/corpus-memory-2026-12/measure.py`'s `row` step from the
readings its `yardstick` step left at the row's commit, never typed.
`layout-0` (`roadmap/briefs/layout-0.md`) wrote row 0, today's layout
on a truer ruler. One machine: the owner's MacBook Air, Apple M4 (four
performance and six efficiency cores), 32 GB, macOS 27.2.1. Bytes are
decimal (1 MB = 10^6 B).

## The table

| Step | Commit | World | Items | Held, dirty / zones, B an item | Id index, dirty / zones, B an item | Gone | empty | line | total | facts | pattern | counted | priced | sorted | named | scoped | one | Load, kept / derived, ms | One-shot `acq`, first / warm, ms | Reloads' dirty, first / most, MB | A landing beside an ask, dirty most, MB | The worst made to happen, dirty most, MB |
| ---: | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | `9d1d63dfe` | owner | 44,103 | 7,445 / 6,435 | 43 / 140 | 553 (0.03 MB of ids) | 13.3 (11.9–13.7) | 4.16 (3.86–4.50) | 16.0 (15.1–16.8) | 3.24 (3.17–3.38) | 10.1 (8.05–11.2) | 26.9 (25.5–28.9) | 0.34 (0.33–0.39) | 4.39 (4.25–4.82) | 24.5 (24.1–25.3) | – | – | 90.4 / 857 | 771 / 104 (102–106) | 326 / 679 (93 Large empty) | none: the world holds no responses it was written from | – |
| 0 | `9d1d63dfe` | owner-1000000 | 1,000,002 | 6,870 / 6,120 | 107 / 215 | 0 (0.00 MB of ids) | 487 (484–492) | 85.7 (82.9–92.1) | 320 (304–333) | 102 (101–106) | 243 (178–280) | 892 (882–904) | 13.3 (13.1–13.6) | 92.1 (88.8–97.3) | 910 (904–931) | – | – | 2,252 / 19,563 | 17,493 / 2,578 (2,551–2,625) | 6,872 / 12,885 (2,577 Large empty, 4,080 swapped) | 8,483 (40 landings) | – |
| 0 | `9d1d63dfe` | w1000000 | 1,000,000 | 6,226 / 6,013 | 107 / 107 | 0 (0.00 MB of ids) | 214 (211–222) | 122 (104–124) | 329 (317–344) | 65.6 (64.2–66.3) | 296 (249–318) | 600 (598–606) | 48.9 (48.3–49.6) | 138 (133–145) | 600 (596–614) | – | – | 1,092 / 17,021 | 14,758 / 1,236 (1,211–1,242) | 6,442 / 13,744 (2,040 Large empty, 3,436 swapped) | 7,838 (40 landings) | – |
| 2 (base) | `5173f765c` | owner | 44,103 | 7,378 / 6,435 | 52 / 140 | 553 (0.03 MB of ids) | 13.3 (12.8–13.9) | 4.03 (3.89–4.35) | 15.4 (14.8–16.8) | 3.15 (3.12–3.24) | 9.34 (7.68–11.9) | 26.8 (26.0–27.4) | 0.40 (0.39–0.44) | 4.31 (4.06–4.55) | 24.6 (23.9–25.1) | 12.2 (12.0–13.8) | 0.50 (0.49–0.50) | 90.1 / 855 | 763 / 101 (100–101) | 328 / 694 (93 Large empty) | none: the world holds no responses it was written from | – |
| 2 (base) | `5173f765c` | owner-1000000 | 1,000,002 | 6,655 / 6,120 | 107 / 215 | 0 (0.00 MB of ids) | 489 (482–495) | 83.7 (80.6–88.9) | 322 (300–336) | 98.3 (97.1–101) | 249 (219–270) | 850 (844–855) | 13.1 (12.9–14.0) | 88.7 (87.7–93.7) | 893 (890–898) | 4,335 (4,322–4,356) | 12.9 (12.6–14.3) | 2,177 / 19,058 | 17,437 / 2,515 (2,488–2,549) | 6,765 / 13,207 (2,577 Large empty, 5,583 swapped) | 8,375 (40 landings) | – |
| 2 (base) | `5173f765c` | w1000000 | 1,000,000 | 6,333 / 6,013 | 107 / 107 | 0 (0.00 MB of ids) | 214 (211–221) | 120 (106–133) | 331 (321–341) | 64.3 (63.7–65.7) | 319 (282–362) | 579 (574–588) | 49.3 (48.2–50.1) | 139 (124–143) | 600 (593–603) | 139 (138–140) | 1.35 (1.34–1.36) | 1,063 / 17,058 | 14,706 / 1,222 (1,196–1,272) | 6,335 / 13,100 (2,040 Large empty, 4,724 swapped) | 7,731 (40 landings) | – |
| 2 | `67ef71d2a` | owner | 44,103 | 7,362 / 6,402 | 52 / 140 | 553 (0.03 MB of ids) | 0.43 (0.39–0.50) | 3.31 (3.23–3.60) | 13.2 (13.0–13.6) | 1.63 (1.58–1.66) | 8.51 (7.20–9.79) | 1.34 (1.28–1.42) | 0.27 (0.26–0.31) | 3.53 (3.35–3.66) | 12.4 (12.0–12.6) | 1.05 (1.01–1.39) | 0.00 (0.00–0.01) | 88.4 / 855 | 752 / 87.5 (87.1–89.1) | 327 / 643 (93 Large empty) | none: the world holds no responses it was written from | – |
| 2 | `67ef71d2a` | owner-1000000 | 1,000,002 | 6,870 / 6,120 | 0 / 215 | 0 (0.00 MB of ids) | 16.5 (16.4–16.9) | 73.0 (67.9–73.9) | 305 (294–313) | 38.1 (37.8–38.4) | 225 (187–272) | 39.4 (38.9–40.5) | 9.01 (8.78–9.09) | 78.0 (75.0–80.2) | 424 (416–435) | 37.3 (37.0–37.7) | 0.01 (0.00–0.01) | 2,165 / 19,172 | 17,522 / 2,063 (2,053–2,079) | 6,657 / 12,992 (2,362 Large empty, 3,114 swapped) | 9,019 (40 landings) | – |
| 2 | `67ef71d2a` | w1000000 | 1,000,000 | 6,440 / 6,013 | 107 / 107 | 0 (0.00 MB of ids) | 7.73 (7.41–7.86) | 96.1 (91.4–99.7) | 326 (315–337) | 36.9 (36.5–37.3) | 268 (219–305) | 28.8 (28.3–29.1) | 11.8 (11.7–12.0) | 114 (107–116) | 401 (397–405) | 15.4 (15.1–15.6) | 0.01 (0.01–0.01) | 1,068 / 16,981 | 14,620 / 1,024 (1,019–1,038) | 6,335 / 13,314 (2,040 Large empty, 3,221 swapped) | 8,375 (40 landings) | – |
| 3 | `157a572ea` | owner | 44,103 | 7,331 / 6,402 | 55 / 140 | 553 (0.03 MB of ids) | 0.42 (0.41–0.48) | 3.45 (3.33–3.53) | 13.4 (13.1–13.9) | 1.60 (1.59–1.63) | 8.33 (6.95–9.75) | 1.26 (1.25–1.38) | 0.27 (0.26–0.30) | 3.51 (3.43–3.59) | 12.5 (12.2–12.8) | 1.03 (1.00–1.14) | 0.00 (0.00–0.01) | 88.4 / 843 | 761 / 90.0 (89.8–91.9) | 325 / 689 (100 Large empty) | none: the world holds no responses it was written from | – |
| 3 | `157a572ea` | owner-1000000 | 1,000,002 | 6,655 / 6,120 | 107 / 215 | 0 (0.00 MB of ids) | 16.5 (16.3–16.7) | 74.0 (71.0–75.4) | 301 (292–306) | 37.9 (37.4–38.2) | 232 (209–286) | 38.2 (37.9–38.7) | 9.52 (9.46–10.2) | 79.0 (78.0–80.8) | 418 (417–427) | 36.8 (36.6–37.2) | 0.01 (0.00–0.01) | 2,132 / 18,881 | 16,699 / 2,053 (2,049–2,061) | 6,657 / 13,422 (2,362 Large empty, 3,329 swapped) | 8,912 (40 landings) | – |
| 3 | `157a572ea` | w1000000 | 1,000,000 | 6,333 / 6,013 | 107 / 107 | 0 (0.00 MB of ids) | 8.04 (7.44–8.39) | 94.1 (89.4–96.4) | 322 (304–327) | 36.7 (36.3–37.0) | 247 (206–316) | 28.1 (27.9–28.4) | 12.1 (11.9–12.3) | 111 (106–116) | 397 (392–399) | 15.4 (15.2–15.6) | 0.01 (0.01–0.01) | 1,055 / 16,733 | 14,372 / 1,046 (1,023–1,074) | 6,335 / 13,314 (2,040 Large empty, 4,188 swapped) | 8,375 (40 landings) | – |
| 3 (again) | `157a572ea` | owner | 44,103 | 7,352 / 6,402 | 55 / 140 | 553 (0.03 MB of ids) | 0.43 (0.40–0.48) | 3.40 (3.25–3.55) | 13.4 (13.0–13.8) | 1.62 (1.58–1.65) | 8.45 (7.22–9.68) | 1.28 (1.22–1.43) | 0.28 (0.27–0.31) | 3.54 (3.45–3.69) | 12.4 (12.3–12.8) | 1.05 (1.02–1.17) | 0.00 (0.00–0.01) | 87.6 / 842 | 745 / 87.0 (86.4–87.3) | 329 / 689 (100 Large empty) | none: the world holds no responses it was written from | – |
| 3 (again) | `157a572ea` | owner-1000000 | 1,000,002 | 6,655 / 6,120 | 107 / 215 | 0 (0.00 MB of ids) | 16.2 (16.1–16.9) | 71.9 (69.7–73.9) | 304 (294–312) | 37.4 (37.0–37.8) | 212 (191–251) | 38.5 (38.3–38.8) | 8.99 (8.93–9.21) | 79.0 (76.7–80.0) | 416 (414–423) | 37.8 (37.2–38.4) | 0.00 (0.00–0.01) | 2,083 / 18,745 | 16,625 / 1,994 (1,987–2,009) | 6,657 / 14,066 (2,577 Large empty, 5,369 swapped) | 8,912 (40 landings) | – |
| 4 | `d7f8ce705` | owner | 44,103 | 1,557 / 648 | 2 / 5 | 553 (0.03 MB of ids) | 0.45 (0.43–0.50) | 3.04 (2.84–3.18) | 16.4 (15.9–17.5) | 0.93 (0.91–0.95) | 7.36 (5.79–9.07) | 0.96 (0.93–0.98) | 0.26 (0.25–0.27) | 3.32 (3.11–3.43) | 8.88 (8.59–9.69) | 1.03 (1.01–1.06) | 0.00 (0.00–0.01) | 202 / 944 | 821 / 185 (183–196) | 68 / 77 (0 Large empty; 77 with swapped, peak 68) | none: the world holds no responses it was written from | none: the world holds no responses it was written from |
| 4 | `0a6d933ae` | owner-1000000 | 1,000,002 | 490 / 356 | 6 / 4 | 0 (0.00 MB of ids) | 16.0 (15.9–16.2) | 63.5 (59.8–64.0) | 367 (354–379) | 23.0 (22.5–26.1) | 193 (159–244) | 25.7 (25.5–26.1) | 3.73 (3.58–3.88) | 70.6 (68.2–71.5) | 315 (314–319) | 30.9 (30.6–31.6) | 0.00 (0.00–0.01) | 4,656 / 20,931 | 18,286 / 4,216 (4,192–4,253) | 490 / 818 (234 Large empty; 818 with swapped, peak 580) | 2,470 (40 landings; 2,470 with swapped, peak 2,551); idle 1,611 (40 landings; 1,611 with swapped, peak 1,412) | 2,792 (33 landings, the last a whole load; 2,792 with swapped, peak 2,722); idle 1,611 (33 landings, the last a whole load; 1,611 with swapped, peak 1,411) |
| 4 | `0a6d933ae` | w1000000 | 1,000,000 | 489 / 400 | 24 / 4 | 0 (0.00 MB of ids) | 8.71 (8.56–8.92) | 81.7 (76.7–87.4) | 398 (383–407) | 17.1 (15.7–17.8) | 243 (202–268) | 16.5 (15.4–17.0) | 6.13 (6.04–6.22) | 99.8 (93.5–104) | 275 (270–280) | 9.42 (9.37–9.59) | 0.03 (0.03–0.03) | 3,674 / 19,192 | 16,258 / 3,267 (3,255–3,287) | 438 / 497 (14 Large empty; 497 with swapped, peak 485) | 2,470 (40 landings; 2,470 with swapped, peak 2,505); idle 501 (40 landings; 501 with swapped, peak 490) | 2,899 (33 landings, the last a whole load; 2,899 with swapped, peak 2,952); idle 921 (33 landings, the last a whole load; 921 with swapped, peak 912) |
| 4t | `91347612d` | owner | 44,103 | 1,531 / 596 | 0 / 5 | 553 (0.03 MB of ids) | 0.34 (0.31–0.38) | 3.01 (2.92–3.21) | 16.4 (16.1–16.8) | 0.95 (0.90–0.97) | 7.52 (6.59–9.53) | 0.85 (0.83–0.89) | 0.26 (0.24–0.27) | 3.17 (3.02–3.32) | 4.73 (4.59–4.87) | 1.00 (0.98–1.03) | 0.00 (0.00–0.01) | 207 / 944 | 850 / 193 (185–198) | 69 / 81 (0 Large empty; 81 with swapped, peak 69) | none: the world holds no responses it was written from | none: the world holds no responses it was written from |
| 4t | `91347612d` | owner-1000000 | 1,000,002 | 391 / 298 | 28 / 4 | 0 (0.00 MB of ids) | 12.3 (11.8–12.5) | 63.7 (61.2–66.2) | 373 (369–389) | 23.4 (23.3–23.6) | 208 (177–243) | 22.8 (22.7–23.0) | 3.19 (3.15–3.50) | 70.2 (66.9–71.6) | 67.8 (67.4–69.7) | 30.6 (30.1–31.2) | 0.00 (0.00–0.01) | 6,109 / 22,324 | 19,747 / 5,665 (5,648–5,700) | 392 / 560 (93 Large empty; 560 with swapped, peak 406) | 723 (40 landings; 723 with swapped, peak 677); named 793 (40 landings; 793 with swapped, peak 706); idle 578 (40 landings; 578 with swapped, peak 499) | 989 (33 landings, the last a whole load; 989 with swapped, peak 836); named 1,074 (33 landings, the last a whole load; 1,074 with swapped, peak 934); idle 840 (33 landings, the last a whole load; 840 with swapped, peak 692) |
| 4t | `91347612d` | w1000000 | 1,000,000 | 437 / 369 | 28 / 4 | 0 (0.00 MB of ids) | 3.79 (3.52–4.68) | 87.0 (79.2–89.4) | 409 (401–424) | 17.8 (17.3–18.2) | 248 (191–312) | 13.4 (12.9–13.7) | 4.63 (4.52–4.84) | 99.7 (94.5–104) | 43.0 (42.3–43.7) | 8.20 (8.14–8.47) | 0.03 (0.03–0.03) | 3,711 / 19,239 | 16,374 / 3,320 (3,291–3,414) | 439 / 448 (3 Large empty; 448 with swapped, peak 439) | 490 (40 landings; 490 with swapped, peak 483); named 522 (40 landings; 522 with swapped, peak 515); idle 453 (40 landings; 453 with swapped, peak 446) | 893 (33 landings, the last a whole load; 893 with swapped, peak 885); named 918 (33 landings, the last a whole load; 918 with swapped, peak 911); idle 836 (33 landings, the last a whole load; 836 with swapped, peak 829) |
| 4k | `bf410de79` | owner | 44,103 | 1,210 / 594 | 12 / 5 | 553 (0.03 MB of ids) | 0.36 (0.34–0.42) | 3.10 (2.96–3.36) | 16.6 (16.1–16.9) | 0.94 (0.92–0.96) | 7.37 (5.69–8.97) | 0.92 (0.90–0.98) | 0.25 (0.25–0.26) | 3.15 (3.09–3.38) | 5.13 (4.80–5.36) | 1.07 (1.04–1.10) | 0.00 (0.00–0.01) | 98.1 / 788 | 684 / 97.5 (96.6–98.0) | 55 / 68 (0 Large empty; 68 with swapped, peak 68) | none: the world holds no responses it was written from | none: the world holds no responses it was written from |
| 4k | `bf410de79` | owner-1000000 | 1,000,002 | 387 / 298 | 28 / 4 | 0 (0.00 MB of ids) | 13.9 (12.2–14.8) | 67.9 (65.5–69.9) | 392 (373–403) | 23.0 (22.9–23.2) | 202 (144–261) | 22.9 (22.7–23.0) | 3.23 (3.19–3.63) | 69.7 (67.1–71.3) | 72.7 (69.7–73.1) | 31.5 (30.5–31.9) | 0.01 (0.00–0.01) | 2,209 / 17,706 | 15,501 / 2,078 (2,072–2,101) | 388 / 586 (93 Large empty; 586 with swapped, peak 453) | 732 (40 landings; 732 with swapped, peak 685); named 799 (40 landings; 799 with swapped, peak 726); idle 579 (40 landings; 579 with swapped, peak 511) | 977 (33 landings, the last a whole load; 977 with swapped, peak 848); named 1,044 (33 landings, the last a whole load; 1,044 with swapped, peak 905); idle 868 (33 landings, the last a whole load; 868 with swapped, peak 733) |
| 4k | `bf410de79` | w1000000 | 1,000,000 | 417 / 362 | 28 / 4 | 0 (0.00 MB of ids) | 3.38 (3.33–4.24) | 84.9 (80.4–89.5) | 418 (409–429) | 19.1 (18.6–19.8) | 226 (209–271) | 13.8 (13.5–14.2) | 4.48 (4.42–4.56) | 99.2 (94.0–102) | 43.7 (42.8–44.8) | 7.97 (7.82–8.04) | 0.03 (0.02–0.03) | 1,066 / 15,683 | 13,508 / 996 (981–1,027) | 419 / 499 (3 Large empty; 499 with swapped, peak 419) | 459 (40 landings; 459 with swapped, peak 440); named 493 (40 landings; 493 with swapped, peak 478); idle 413 (40 landings; 413 with swapped, peak 400) | 861 (33 landings, the last a whole load; 861 with swapped, peak 827); named 888 (33 landings, the last a whole load; 888 with swapped, peak 857); idle 806 (33 landings, the last a whole load; 806 with swapped, peak 772) |
| 5 | `231926054` | owner | 44,103 | 1,196 / 594 | 10 / 5 | 553 (0.03 MB of ids) | 0.37 (0.34–0.38) | 1.86 (1.75–1.92) | 4.03 (3.93–4.26) | 0.95 (0.92–0.97) | 3.37 (2.82–3.59) | 0.87 (0.86–0.90) | 0.26 (0.25–0.28) | 1.92 (1.83–1.96) | 4.82 (4.65–5.06) | 1.03 (0.98–1.08) | 0.00 (0.00–0.01) | 98.9 / 796 | 688 / 98.0 (96.5–98.5) | 55 / 72 (0 Large empty; 72 with swapped, peak 72) | none: the world holds no responses it was written from | none: the world holds no responses it was written from |
| 5 | `231926054` | owner-1000000 | 1,000,002 | 387 / 298 | 28 / 4 | 0 (0.00 MB of ids) | 11.1 (10.9–11.6) | 24.0 (23.2–28.0) | 32.5 (31.9–33.1) | 23.8 (23.5–24.7) | 32.3 (30.6–35.1) | 22.6 (22.4–23.2) | 3.40 (3.29–3.57) | 28.1 (27.1–28.9) | 69.4 (67.7–69.9) | 30.8 (30.0–31.1) | 0.00 (0.00–0.01) | 2,203 / 17,748 | 15,450 / 2,076 (2,067–2,082) | 389 / 704 (93 Large empty; 704 with swapped, peak 455) | 733 (40 landings; 733 with swapped, peak 685); named 802 (40 landings; 802 with swapped, peak 717); idle 590 (40 landings; 590 with swapped, peak 521) | 985 (33 landings, the last a whole load; 985 with swapped, peak 841); named 1,035 (33 landings, the last a whole load; 1,035 with swapped, peak 901); idle 900 (33 landings, the last a whole load; 900 with swapped, peak 769) |
| 5 | `231926054` | w1000000 | 1,000,000 | 417 / 362 | 28 / 4 | 0 (0.00 MB of ids) | 3.45 (3.39–4.25) | 32.1 (30.6–32.6) | 45.6 (44.0–46.3) | 17.5 (17.1–19.5) | 36.7 (33.3–38.2) | 13.4 (13.2–13.6) | 4.19 (4.16–4.39) | 42.2 (40.4–42.9) | 43.5 (42.7–44.6) | 7.67 (7.54–7.90) | 0.03 (0.03–0.03) | 1,059 / 15,706 | 13,305 / 978 (969–987) | 419 / 645 (3 Large empty; 645 with swapped, peak 419) | 458 (40 landings; 458 with swapped, peak 437); named 489 (40 landings; 489 with swapped, peak 470); idle 416 (40 landings; 416 with swapped, peak 403) | 860 (33 landings, the last a whole load; 860 with swapped, peak 826); named 884 (33 landings, the last a whole load; 884 with swapped, peak 850); idle 807 (33 landings, the last a whole load; 807 with swapped, peak 773) |

What each cell is, and the step of `measure.py` that read it:

- **Items**: the pc items held, live.
- **Held** (`phases`, its held run over the kept file): bytes an item
  of the corpus held over the opened store, by vmmap's total dirty
  bytes and by the malloc zones' allocated bytes.
- **Id index**: the same, from the corpus held to its index of ids made
  (`Corpus::held` of one item: the `ids` checkpoint). It is no part of
  "Held".
- **Gone**: the ids a live read leaves out, from the store's rows
  (`CorpusHeader::gone`), which the corpus keeps in its map of what
  left, and their ids' bytes; the map's own bytes are in no reading.
- **The nine asks** (`warm`): one holder, each ask 11 times after one
  untimed, its median and its range in ms, on the crate's own choice of
  workers: `tools/ask-times.py`'s eight (`empty`, `line`, `total`,
  `facts`, `pattern`, `counted`, `priced`, `sorted`), then `named`,
  every item ordered by name. A bar is met where the whole range is
  under it.
- **scoped** and **one** (`warm`, as the nine are asked): `priced` over
  a scope that names places (C204), every location that holds an item,
  whose matches are the unscoped ask's, and the corpus's first item's
  location alone. Readings taken before `layout-2` asked them hold
  neither, and their cells are `–`.
- **Load, kept / derived** (`phases`): the median of the loads of each
  kind in the phases' processes (20 each), in ms.
- **One-shot `acq`** (`oneshot`): the release `acq --json search
  --realm pc --limit 10` with no words, from start to exit: first with
  no kept file, so it derives, then the median and range of 11 more.
- **Reloads' dirty** (`reload`): one holder loading 40 times, `live`
  and `all` by turns: vmmap's total dirty bytes at the first load and
  at their most, in MB, with "Malloc Large (empty)" at that most, and
  what vmmap says was swapped (compressed) where any was.
- **A landing beside an ask** (`reload`): 40 landings of one tab, each
  read after the next corpus is made while an ask (`empty`) still
  answers over the one before it: the dirty bytes at their most, in MB
  (the design's decision 11). From row 4 the cell is cut twice: so,
  then after `idle`, the same 40 landings with the corpus before each
  held and no ask answering over it. A world that holds no responses
  it was written from lands none, and the cell says why.
- **The worst made to happen** (`reload`, `layout-4`'s decision 10): the
  example's `doubling`, the first tab landed again and again with a
  text on each item no landing carried before, sized so the tables
  double in about 32 landings, each read while an ask (`empty`) answers
  over the corpus before it, until the corpus after one is a whole
  load: the dirty bytes at their most, how many landings, and what was
  swapped; then after `idle`, the same with the corpus before each
  landing held idle. Readings taken before `layout-4` hold none, and
  their cells are `–`.
- **Beside `named`** (from row 4t, in both cells): the same landings and
  the same worst with `named`, the asks' worst by what it holds at once
  (`reports/transients.md`), answering in place of `empty`, cut between
  the `empty` reading and `idle`.
- **With swapped, peak** (from row 4, beside the reloads, the landings
  and the worst): of each process, the most of dirty with what was
  swapped beside it, and the most of `footprint`'s peak, which counts
  what a load held between two readings, in MB. The bars of
  `layout-4` are read from these.

The design's bars (decision 11) are read from dirty: footprint leaves
out pages that hold live data (`reports/alloc.md`), so it is read
(`raw/` beside the readings) but no cell carries it.

## Row 0

Taken on 2026-12-13 at `9d1d63dfe`, after the fix for #95
(`a04585624`: no list the size of a corpus grown by push), so the
reloads are measured with it. From the repository's root, each step
alone and in this order, nothing else running (the load average 2.4
before the first and 3.4 after the last), with
`M="python3 -I audits/corpus-memory-2026-12/measure.py"` and
`OUT=~/.cache/acq-investigation/steps`; each step's wall time:

```sh
$M owner owner --out $OUT                  #    0 s
$M yardstick owner --out $OUT              #   77 s
$M world owner-1000000 --out $OUT          #  739 s
$M yardstick owner-1000000 --out $OUT      # 1318 s
$M world 1000000 --out $OUT                #  151 s
$M yardstick 1000000 --out $OUT            # 1030 s
$M row owner --out $OUT --step 0           # each line of the table
$M row owner-1000000 --out $OUT --step 0
$M row 1000000 --out $OUT --step 0
```

Every step exited 0. Each of the 40 landings had the ask answering
beside it (the readings' `answered_beside`, never 0), and each `ids`
checkpoint took 89 to 114 ms at the millions, so the index was made
there and the load had not made it.

## Row 2 (base)

`layout-2` (`roadmap/briefs/layout-2.md`, decision 6) is judged against
this row: today's layout at the commit that added the `scoped` and
`one` cells and changed nothing under `src/`, taken on 2026-12-13 over
row 0's worlds into an output directory of its own, each world alone
and in this order, nothing else running (the load average 2.0 before
the first and 2.2 after the last), with
`W=~/.cache/acq-investigation/steps/worlds` and
`OUT=~/.cache/acq-investigation/layout-2/base`; each step's wall time:

```sh
$M yardstick owner --out $OUT --worlds $W            #   76 s
$M yardstick owner-1000000 --out $OUT --worlds $W    # 1358 s
$M yardstick 1000000 --out $OUT --worlds $W          # 1049 s
$M row owner --out $OUT --worlds $W --step "2 (base)"
$M row owner-1000000 --out $OUT --worlds $W --step "2 (base)"
$M row 1000000 --out $OUT --worlds $W --step "2 (base)"
```

Every step exited 0. As at row 0, `phases` removed each world's kept
file before each load it times as derived, and the loads after read
what it kept.

## Row 2

`layout-2`'s row: its last code commit, taken on 2026-12-13 over row
0's worlds into an output directory of its own, each world alone and in
this order, nothing else running, with
`W=~/.cache/acq-investigation/steps/worlds` and
`OUT=~/.cache/acq-investigation/layout-2/final`. The load average was
6.3 before the first, decaying from the step's own builds and tests,
and 2.9 after the last; each step's wall time:

```sh
$M yardstick owner --out $OUT --worlds $W            #  118 s
$M yardstick owner-1000000 --out $OUT --worlds $W    # 1260 s
$M yardstick 1000000 --out $OUT --worlds $W          # 1022 s
$M row owner --out $OUT --worlds $W --step 2
$M row owner-1000000 --out $OUT --worlds $W --step 2
$M row 1000000 --out $OUT --worlds $W --step 2
```

Every step exited 0. At `owner-1000000` every reading of `empty`,
`priced`, `facts`, `counted` and `scoped` is under 100 ms and `one`'s
median under 1 ms; at `owner`, `scoped` is 0.78 ms over `priced`,
median against median.

## Row 3

`layout-3`'s row (`roadmap/briefs/layout-3.md`): its last code commit,
where every reader that decides an answer reads an item through the
handles, taken on 2026-12-13 over row 0's worlds into an output
directory of its own, each world alone and in this order, nothing else
running, with `W=~/.cache/acq-investigation/steps/worlds` and
`OUT=~/.cache/acq-investigation/layout-3/final`; each step's wall time
and the load average before it:

```sh
$M yardstick owner --out $OUT --worlds $W            #   75 s, 2.8
$M yardstick owner-1000000 --out $OUT --worlds $W    # 1288 s, 5.7
$M yardstick 1000000 --out $OUT --worlds $W          # 1009 s, 2.0
$M row owner --out $OUT --worlds $W --step 3
$M row owner-1000000 --out $OUT --worlds $W --step 3
$M row 1000000 --out $OUT --worlds $W --step 3
```

`owner-1000000` began before the load had settled from the run before
it: the wait read the wrong field of `vm.loadavg`. Every step exited 0.
Against row 2 every ask's median is within 5% or inside row 2's range,
held by the zones is equal, and each load and one-shot is within 10%,
but for two cells, each world taken once more into a directory of its
own (`layout-3/final-owner-again`, `layout-3/final-owner-1000000-again`)
and cut as `3 (again)`:

- `owner`'s reloads at their most, 689 MB against row 2's 643 (7.2%
  over), 689 again. The zones hold the same bytes at every reload in
  both (327 MB at the most); what differs is malloc's small regions
  that stay dirty. The same reading at row 2's commit, taken again the
  same day, is 643; with a comment added to `answer.rs` and nothing
  else, 674; at `2a8648da0`, which adds the handles and no caller, 623;
  at `3eab1f2b5`, 670; at `0f2379cdb`, 696. A build moves it by about
  5% whatever its code, and each build repeats its own. These five
  are `reload` alone, run from worktrees at each commit, each alone but
  begun through the same faulty wait.
- `owner-1000000`'s `priced`, 9.52 ms (9.46–10.2) against 9.01
  (8.78–9.09), in the take begun at 5.7; 8.99 (8.93–9.21) again, at 1.9.
  That take's reloads at their most are 14,066 MB against 12,992 (8.3%
  over), where the first read 13,422 (3.3% over): one build's two takes
  differ by 644 MB, with Malloc Large empty at 2,577 MB against 2,362
  and 5,369 MB swapped against 3,329.

## Row 4

`layout-4`'s row (`roadmap/briefs/layout-4.md`): the corpus holds an
item's normal form, taken on 2026-12-13 over row 0's worlds into an
output directory of its own, each world alone and in this order,
nothing else running, each begun with the load average's first figure
under 2 (1.96, 1.87, 1.80), with
`W=~/.cache/acq-investigation/steps/worlds` and
`OUT=~/.cache/acq-investigation/layout-4/final2`:

```sh
$M yardstick owner --out $OUT --worlds $W            #  119 s
$M yardstick owner-1000000 --out $OUT --worlds $W    # 1377 s
$M yardstick 1000000 --out $OUT --worlds $W          # 1087 s
$M row owner --out $OUT --worlds $W --step 4
$M row owner-1000000 --out $OUT --worlds $W --step 4
$M row 1000000 --out $OUT --worlds $W --step 4
```

Every step exited 0. `owner` names `d7f8ce705`, the step's last code
commit, and the millions `0a6d933ae`, which adds a review's file to it
and no code: the commit landed while `owner` ran. A first take at
`cfff5c4b3`, before the review's fix round, is in `layout-4/final`:
at `owner-1000000` it read 492 / 356 held and 874 MB at the reloads'
most, and its `doubling` failed at `w1000000`, the fault the round
fixed.

Against the brief's done-when:

- **Held and the id index, under 500 B an item by dirty:** 496 at
  `owner-1000000`, met; 513 at `w1000000`, missed by 13 (404 by the
  zones).
- **The reloads with what was swapped, and that process's peak, under
  1,000 MB:** 818 and 580 at `owner-1000000`, 497 and 485 at
  `w1000000`. Met.
- **A landing and the worst, the ask idle, under 1,000 MB:** 501 and
  921 at `w1000000`, met; 1,611 and 1,611 at `owner-1000000`, missed.
  A landing of one tab costs 1.1 GB there over the corpus at rest,
  with nothing answering.
- **Beside an answering ask** (no bar here): 2,470 and 2,792, 2,470
  and 2,899.
- **No ask's median over 1.25 times its baseline's:** the largest is
  `total`, 367 against 304 at `owner-1000000` (1.21) and 398 against
  322 at `w1000000` (1.24). Met. Every ask whose whole range was
  under 100 ms is still.
- **The load from the kept file** (no bar here): 4,656 ms against
  2,083 and 3,674 against 1,055; a one-shot `acq`, 4,216 against
  1,994.

Where the bytes are, by the tables' and the columns' lengths
(`corpus-bytes`'s `bytes` reading at the `load` checkpoint of
`phases`), in MB:

| | owner | owner-1000000 | w1000000 |
| --- | ---: | ---: | ---: |
| The tables, but the ids | 5.91 | 5.91 | 14.2 |
| The strings that are ids | 0.08 | 1.87 | 0.14 |
| Bodies, fixed rows (184 B an item) | 8.11 | 184 | 184 |
| Bodies, runs | 1.17 | 26.8 | 31.7 |
| Bodies, what a location says | 0.05 | 1.21 | 0.16 |
| Placements, price columns | 0.18 | 4.00 | 4.00 |
| Placements, the rest | 1.11 | 24.6 | 105 |
| Holdings | 0.26 | 5.81 | 4.24 |
| Index of ids | 0.18 | 4.00 | 4.00 |
| **All, B an item** | **386** | **258** | **348** |

The ceiling: `owner-1000000` holds the copy's items 22.7 times
(1,000,002 over 44,103) and its tables once, 5.91 MB. Counted once a
copy they are 134 MB, 128 B an item more: 386 by the lengths, 484 by
the zones (356 and 128), 618 by dirty. Under 500 by the first two and
over by dirty: missed as the brief reads the bar.

What the row says beyond the bars: seven tenths of what is held is the
fixed row; the synthetic world's placements are 105 B an item, each
priced item holding a price of its own (see "The worlds"); and dirty
runs 134 B an item over the zones at rest, the load's freed memory
that the allocator keeps (the second builder's reading, in
`6ff29dc68`'s message).

## Row 4t

`layout-4t`'s row (`roadmap/briefs/layout-4t.md`): a landing, an ask and
a load allocate for what they hold, and the fixed row holds what most
items have (`reports/transients.md`). Taken on 2026-12-14 at
`91347612d`, the step's last code commit, over row 0's worlds into an
output directory of its own, each world alone and in this order,
nothing else running, each begun with the load average's first figure
under 2 (1.67, 1.74, 1.69), with
`W=~/.cache/acq-investigation/steps/worlds` and
`OUT=~/.cache/acq-investigation/layout-4t/final`:

```sh
$M yardstick owner --out $OUT --worlds $W            #   78 s
$M yardstick owner-1000000 --out $OUT --worlds $W    # 1594 s
$M yardstick 1000000 --out $OUT --worlds $W          # 1128 s
$M row owner --out $OUT --worlds $W --step 4t
$M row owner-1000000 --out $OUT --worlds $W --step 4t
$M row 1000000 --out $OUT --worlds $W --step 4t
```

Every step exited 0. A take at `151edc034`, before the read's columns
by location were sized once, is in `layout-4t/final-151edc034`: at
`owner-1000000` it read the same 1,074 beside `named` at the worst and
739 beside `empty`. A first take at `7a0a295b6` read `named` at 539 ms,
the order reading texts, which `151edc034` fixed.

Against the brief's done-when:

- **The landing and the worst, with swapped, and each process's peak,
  under 1,000 MB:**
  - at `w1000000`, met in every reading: a landing 490 beside `empty`,
    522 beside `named`, 453 idle; the worst 893, 918 and 836; the peaks
    483, 515, 446, 885, 911 and 829.
  - at `owner-1000000`, a landing met: 723, 793 and 578 (peaks 677, 706
    and 499). The worst met beside `empty` (989, peak 836) and idle
    (840, peak 692), and **missed beside `named`: 1,074 dirty**, its peak
    934. At that reading the zones hold 663 MB and "Malloc Large
    (empty)" 262.
  - the reloads: 560 (peak 406) and 448 (peak 439). Met.
- **Held and the id index, under 500 B an item by dirty:** 419 at
  `owner-1000000` (391 and 28), 465 at `w1000000` (437 and 28). Met.
- **The ceiling, under 500:** 341 by the lengths, 432 by the zones, 549
  by dirty. **Missed by dirty**, as row 4's 618 was.
- **No ask's median over 1.1 times row 4's:** the largest are `pattern`
  at `owner-1000000`, 208 against 193 (1.08), and `line` at `w1000000`,
  87.0 against 81.7 (1.06). Met. Every ask whose whole range was under
  100 ms is still. `named` is 67.8 against 315 and 43.0 against 275.
- **`reports/transients.md` holds its before and its after.** Met.
- **The oracle runs as it did,** no golden or expectation changed: the
  gate at the last code commit is green. Met.
- **The load from the kept file** (no bar): 6,109 ms against row 4's
  4,656, and 3,711 against 3,674; a one-shot `acq`, 5,665 against 4,216.
  Decision 4's batches made it slower at the owner's shape.

Where the bytes are, in MB:

| | owner | owner-1000000 | w1000000 |
| --- | ---: | ---: | ---: |
| The tables, but the ids | 6.02 | 6.02 | 14.35 |
| The strings that are ids | 0.08 | 1.87 | 0.14 |
| Bodies, fixed rows (128 B an item) | 5.65 | 128 | 128 |
| Bodies, runs | 1.17 | 26.8 | 31.7 |
| Bodies, what a location and some items say | 0.44 | 9.95 | 22.0 |
| Placements, price columns | 0.18 | 4.00 | 4.00 |
| Placements, the rest | 1.11 | 24.6 | 105 |
| Holdings | 0.26 | 5.81 | 4.24 |
| Index of ids | 0.18 | 4.00 | 4.00 |
| **All, B an item** | **342** | **211** | **314** |

The ceiling: `owner-1000000` holds the copy's items 22.7 times and its
tables once, 6.02 MB; counted once a copy they are 137 MB, 130 B an item
more: 341 by the lengths, 432 by the zones (298, 4 and 130), 549 by
dirty.

A second take of the memory cells at `owner-1000000`, at `0ec329767`
(the row's code and the place order's fix), from a clone of the world
and a scratch driver (`reports/transients.md`, "The allocator, six
ways", arrangement 1): the reloads 578 (peak 407); a landing beside
`named` 814 (756); the worst beside `empty` 736 (867) and beside
`named` **811 dirty, peak 1,006**. So the worst beside `named` reads
1,074 and 934 in one take and 811 and 1,006 in the other: at the bar,
over it by one reading or the other each time, and not under it with
room.

What the row says beyond the bars: what is live at the worst is well
under the bar, and what is over it is large blocks a whole load frees
and the system's allocator keeps. With that cache off the same worst
reads 683 dirty and peaks at 556. No allocator the tree could ship
gives that: six arrangements were read, and mimalloc peaks higher than
the system's (`transients.md`). So C213 stands as it is, and the miss
is carried to `layout-4k`, which makes the whole load anew and so
decides what blocks it frees. Held fell 99 B an item at the owner's
shape, 56 of them the fixed row, the rest the load's freed blocks no
longer kept at rest.

## Row 4k

`layout-4k`'s row (`roadmap/briefs/layout-4k.md`): a kept block is what
the corpus holds of a location, its body and the values it names with
their hashes, and a load makes a body of it with no struct between.
Taken on 2026-12-14 at `bf410de79`, the fix round's last code commit
(`roadmap/reviews/layout-4k-9c92a1254.md`), over row 0's worlds into an
output directory of its own, each world alone and in this order under
`caffeinate -i`, nothing else running, each begun with the load
average's first figure under 2 (1.82, 1.92, 1.72), with
`W=~/.cache/acq-investigation/steps/worlds` and
`OUT=~/.cache/acq-investigation/layout-4k/final2`:

```sh
$M yardstick owner --out $OUT --worlds $W            #  120 s
$M yardstick owner-1000000 --out $OUT --worlds $W    # 1189 s
$M yardstick 1000000 --out $OUT --worlds $W          #  867 s
$M row owner --out $OUT --worlds $W --step 4k
$M row owner-1000000 --out $OUT --worlds $W --step 4k
$M row 1000000 --out $OUT --worlds $W --step 4k
```

Every step exited 0. Before the fix round, the first take at
`f3a6e4680` (`layout-4k/final`) read the kept load at 3,705 ms at
`owner-1000000` and 1,081 at `w1000000`, the derived load at 19,522 and
15,879, and a warm one-shot `acq` at 3,620 and 1,003.

Against the brief's done-when:

- **The load from the kept file, no slower than row 3's:** **missed at
  both, by little**: 2,209 ms against 2,132 at `owner-1000000` (1.04
  times, 77 ms) and 1,066 against 1,055 at `w1000000` (1.01 times,
  11 ms). The first take read 3,705 and 1,081.
- **A warm one-shot `acq`, no slower than row 3's:** **missed at
  `owner-1000000` by 25 ms**, 2,078 against 2,053 (1.01 times; the
  first take 3,620); met at `w1000000`, 996 against 1,046.
- **The derived load, at most 1.1 times row 3's:** met: 17,706 against
  18,881 (0.94) and 15,683 against 16,733 (0.94).
- **A one-shot `acq` loading from the kept file peaks under 1,000 MB:**
  met: the warm shots' peaks reach 481 and 430. The first shot, which
  derives, peaks at 1,405 and 1,128.
- **Every memory bar row 4t met, still met:** met. A landing 732, 799
  and 579 at `owner-1000000` (peaks 685, 726, 511) and 459, 493 and 413
  at `w1000000`; the worst beside `empty` 977 (peak 848) and idle 868
  (733) at `owner-1000000`, and 861, 888 and 806 at `w1000000` (827,
  857, 772); the reloads 586 (peak 453) and 499 (419); held and the id
  index 415 and 445 B an item.
- **No ask's median over 1.1 times row 4t's:** **missed by `empty` at
  `owner-1000000`**, 13.9 against 12.3 (1.13; its range 12.2 to 14.8),
  where the first take read 12.4 over the same ask's code: the fix
  round changed nothing an ask runs. The `warm` step taken once more
  at the same commit (`layout-4k/warm-again`) read it 12.0 (11.7 to
  12.5): the 13.9 was the take, not the code. Every other ask is met
  at both:
  the largest are `named` at `owner-1000000`, 72.7 against 67.8 (1.07),
  and `facts` at `w1000000`, 19.1 against 17.8 (1.07).
- **The decoder's property test reads the new form,** and **the oracle
  runs as it did,** no golden or expectation changed: the gate at
  `bf410de79` is green. Met.

Where the kept load's time goes, by `examples/ask-split.rs` (release,
the median of three warm runs) over a copy of `owner-1000000` (row 3's
and the first take's under `~/.cache/acq-investigation/layout-4k/worlds`,
the fix round's under `~/.cache/acq-investigation/layout-4k-fix/worlds`),
in ms:

| | row 3 `157a572ea` | 4k `f3a6e4680` | 4k `bf410de79` |
| --- | ---: | ---: | ---: |
| The kept file read (`kept_read`) | 432 | 238 | 258 |
| Its decode and making (`kept_decode`) | 107 | 666 | 673 |
| Placing | 80 | 66 | 65 |
| The pricing read (`pricing_read`) | 421 | 1,957 | 460 |
| The pricing made (`pricing_resolve`) | 467 | 360 | 357 |
| **Whole** | **2,203** | **3,749** | **2,273** |

The pricing read was slow by what each narrowed batch of 1,024
locations read again, not by the narrowing: the frame's head, whose two
listing bases each walk back over every stash fetch in `responses`
(16 ms a batch, 1,185 ms over a load's 87), and each character the batch
names, read by an `OR` on its id that SQLite answers by scanning every
character (438 ms). The head is now read once a league
(`Store::pricing_frame_head`) and a character by its key; the batches
stay. What is left over row 3 is the block's own part, read, decode and
making, 931 against 539, less what the pricing made (110 ms) and
placing gained.

The landing's allocation, read as `reports/transients.md` reads it (the
tracer, the second landing idle, at a copy of `owner-250000`), is the
same before the fix round and after it: 18.6 MB over its start, 81.8 MB
allocated, 48.0 MB in 42 blocks of 256 KB or more.

The kept bytes an item, from the file the yardstick's kept load read,
`grep kept_file_bytes $OUT/readings/<world>/phases.jsonl`, and row 4t's
from `~/.cache/acq-investigation/layout-4t/final`: 1,379 before and 703
after at `owner` (60,829,696 and 30,990,336), 1,382 and 704 at
`owner-1000000` (1,381,990,400 and 704,204,800), 1,121 and 482 at
`w1000000` (1,121,488,896 and 482,217,984). At `owner` the blocks
themselves are 635 B an item (`select sum(length(value)) from kept`,
27,991,399 in 3,662 blocks), the rest of the file SQLite's.

The readings with no bar, against row 4t's two takes:

- **The worst beside `named`** at `owner-1000000`: 1,044 dirty, peak
  905, as row 4t's first take read 1,074 (peak 934) and its second 811
  (peak 1,006), and this step's first take 1,074 (peak 967): at the bar
  again. At that reading the zones hold 659 MB allocated against 4t's
  663, and "Malloc Large (empty)" 230 against 262: what the whole load
  frees in large blocks that the system's allocator keeps is still what
  is over the bar. At `w1000000` it reads 888 (peak 857) against 918
  (911), its large empty 5 MB.
- **The ceiling, by dirty:** 545 (341 by the lengths, 432 by the zones),
  against row 4t's 549.

## Row 5

`layout-5`'s row (`roadmap/briefs/layout-5.md`): what an ask makes of a
value is found once in the ask and read by the value's number after.
Taken on 2026-12-15 at `231926054`, the fix round's last commit, with
the gate green there, over row 0's worlds into an output directory of
its own, each world alone and in this order under `caffeinate -i`,
nothing else running, each begun with the load average's first figure
under 2 (1.87, 1.99, 1.93), with
`W=~/.cache/acq-investigation/steps/worlds` and
`OUT=~/.cache/acq-investigation/layout-5/final`:

```sh
$M yardstick owner --out $OUT --worlds $W            #  124 s
$M yardstick owner-1000000 --out $OUT --worlds $W    # 1186 s
$M yardstick 1000000 --out $OUT --worlds $W          #  852 s
$M row owner --out $OUT --worlds $W --step 5
$M row owner-1000000 --out $OUT --worlds $W --step 5
$M row 1000000 --out $OUT --worlds $W --step 5
```

Every step exited 0. The asks on one worker, which `row` prints beneath
the row (`warm`, `roadmap/briefs/layout-5.md`, decision 7), median and
range in ms:

| Ask | owner | owner-1000000 | w1000000 |
| --- | ---: | ---: | ---: |
| `empty` | 0.37 (0.36–0.40) | 11.9 (11.7–13.5) | 5.08 (4.96–6.06) |
| `line` | 4.60 (4.55–4.86) | 81.8 (81.4–83.8) | 97.4 (95.3–98.2) |
| `total` | 9.36 (9.23–9.50) | 96.0 (95.1–97.1) | **120 (119–122)** |
| `facts` | 2.69 (2.66–2.81) | 77.3 (76.8–79.3) | 67.4 (67.1–68.7) |
| `pattern` | 6.97 (6.88–7.14) | **101 (100–104)** | **111 (108–119)** |
| `counted` | 2.06 (2.02–2.09) | 68.1 (67.2–68.5) | 51.0 (50.7–51.9) |
| `priced` | 0.59 (0.59–0.60) | 13.0 (13.0–13.9) | 20.6 (19.6–20.9) |
| `sorted` | 4.77 (4.70–4.95) | 87.6 (86.0–88.3) | **109 (106–110)** |
| `named` | 4.72 (4.67–4.86) | 69.8 (69.5–74.0) | 45.8 (44.7–46.4) |
| `scoped` | 1.32 (1.31–1.40) | 41.8 (41.6–42.9) | 24.0 (23.9–24.6) |
| `one` | 0.00 (0.00–0.00) | 0.00 (0.00–0.00) | 0.03 (0.03–0.06) |

Against the brief's done-when:

- **Every ask's whole range under 100 ms at `owner-1000000` and
  `w1000000`, on the crate's own choice of workers:** met. The slowest
  are `named`, 69.4 (67.7 to 69.9) at `owner-1000000`, and `total`,
  45.6 (44.0 to 46.3) at `w1000000`; row 4k's `total` was 392 and 418,
  its `pattern` 202 and 226.
- **The same on one worker:** **missed by four asks**, each a near miss
  for the series' end with the owner (the brief's Rules), not worked on
  here: `pattern` at `owner-1000000`, 101 (100 to 104); at `w1000000`
  `total` 120 (119 to 122), `pattern` 111 (108 to 119) and `sorted` 109
  (106 to 110). Every other ask is under at both; the nearest is `line`
  at `w1000000`, 97.4 (95.3 to 98.2).
- **No ask's median over row 4k's by more than a tenth, at any of the
  three worlds:** met, so no `warm` was taken again. The largest are
  `priced` at `owner-1000000`, 3.40 against 3.23 (1.05), and `priced`
  and `empty` at `owner`, 0.26 against 0.25 (1.04) and 0.37 against
  0.36 (1.03). `total` is 0.08 and 0.11 of row 4k's at the millions,
  `pattern` 0.16 at both.
- **`one` under 1 ms:** met, 0.00 and 0.03.
- **Every memory reading row 4k met, still met:** met. A landing 733,
  802 and 590 at `owner-1000000` (peaks 685, 717, 521), against row
  4k's 732, 799 and 579; 458, 489 and 416 at `w1000000` (437, 470, 403)
  against 459, 493 and 413. The worst beside `empty` 985 (peak 841)
  and idle 900 (769) at `owner-1000000`, against 977 and 868; 860, 884
  and 807 at `w1000000` (826, 850, 773) against 861, 888 and 806. The
  reloads 704 (peak 455) and 645 (419), against 586 (453) and 499
  (419): under the bar, and higher than row 4k's. What the reloading
  process holds is what it held: its zone's allocated bytes read 312 MB
  at the last load in both rows' takes at `owner-1000000`, and its
  peak is the same. The rise is in pages the allocator keeps dirty
  after a load is dropped, the zone's fragmentation, 239 MB at the
  median against 164 (`reload.jsonl` of `layout-5/final` and
  `layout-4k/final2`); whether the asks' new allocations cause it or a
  take differs from a take by that much is not known, and the series'
  close reads it on the resident programs (#565). Held and the id index
  415 and 445 B an item, as row 4k's.
- **What the readings of the heaviest ask hold at a million**
  (`reports/evaluation.md`, counted from the maps): `total` at
  `w1000000` on the crate's workers, 24.5 MB in all while it answers
  (3.0 MB of it the rows' heap, 3.07 MB one worker's most); on one
  worker, the same ask's 5.79 MB. At `owner-1000000` the heaviest is
  `pattern`, 13.1 MB in all. Every reading dies with its ask.
- **`reports/evaluation.md` holds its before and its after,** and
  **decision 6's oracle runs in the tests' one door,** no golden or
  expectation changed: met. The gate at `231926054` is green.

The readings with no bar, against row 4k's: the worst beside `named` at
`owner-1000000`, 1,035 dirty, peak 901, against 1,044 and 905; at
`w1000000`, 884 (850) against 888 (857). The kept load 2,203 ms and
1,059 against 2,209 and 1,066; a warm one-shot `acq` 2,076 and 978
against 2,078 and 996; the derived load 17,748 and 15,706 against
17,706 and 15,683. The bytes held are row 4t's, line for line.

## The resident programs

`layout-6` (`roadmap/briefs/layout-6.md`, #565): C229's bar (a million
items held within 1 GB, a search of them within 100 ms) read on the
three programs a user leaves running, where every row above was read
from the example on the system's allocator. Taken on 2026-12-15 at
`813e13c0b` (the samples and the reading with the large cache off at
`7404f51eb`, which adds the sampler and changes no reading; the worst
with `named` asked, staged, and the window's evaluated asks sampled at
`03c58b792`, under `final2`, its load 1.71 to 1.99), from
`cargo build --release --workspace` in the tree with no feature,
variable or setting a user would not have, and the example that changes
a store from `cargo build --release -p acquisition-search --example
corpus-bytes` (the driver refuses an executable missing or older than a
file its build read), over APFS clones of row 0's
worlds under `~/.cache/acq-investigation/layout-6/worlds`, each reading
alone under `caffeinate -i`, begun with the load average's first figure
under 2 (1.39 to 1.99 across the 32 readings and samples), the mock provider, no daemon and
no keyring. The driver is
`audits/corpus-memory-2026-12/resident.py`, its readings under
`~/.cache/acq-investigation/layout-6/final`. In zsh or bash, from the
tree's root, for each world `owner-1000000` then `w1000000` (`world=`),
each program `web`, `mcp`, `desktop` (`program=`) and each phase in this
order:

```sh
resident() { python3 -I audits/corpus-memory-2026-12/resident.py "$@"; }
W=~/.cache/acq-investigation/layout-6/worlds OUT=~/.cache/acq-investigation/layout-6/final
resident $program asks    $W/$world --out $OUT   # held, then the asks
resident $program reload  $W/$world --out $OUT   # web and mcp: 40 loads by membership
resident $program landing $W/$world --out $OUT   # 40 landings, each then a search
resident $program alone   $W/$world --out $OUT   # the doubling to a whole load
resident $program worst   $W/$world --out ${OUT}2   # the same, each landing staged with `named`
resident web sample $W/owner-1000000 --out $OUT --ask named     # and mcp scoped, desktop line, desktop named
MallocLargeCache=0 resident mcp asks $W/owner-1000000 --out ~/.cache/acq-investigation/layout-6/large-cache-off   # and desktop
```

Every reading exited 0 and every program it started was stopped by its
pid. Each is driven as a user's client drives it: `acq web
--no-browser` by GET `search` with the form's fields and `Accept:
application/json`; `acq-mcp` by `tools/call search` on its stdio, as an
agent's host sends it; `acq-desktop --no-window` by POST `ask` with the
body the page's `ask.js` sends (an address, the acts, 40 rows: a list
pane's height), not a headless browser. Memory is the program's own
process, read as `measure.py` reads the example's. A store is changed
by `corpus-bytes landing` and `corpus-bytes doubling --idle` in a process
of their own, each checkpoint held until the program has searched over
what it wrote.

### How each holds its corpus

- **`acq web`** (`crates/acquisition-cli/src/web/mod.rs`, `Web::corpus`):
  one `Holder` for the server's life. Each request runs on a blocking
  thread and asks the holder, which hands out its one corpus where it is
  of the request's realm and membership and current
  (`Corpus::is_current`: the store, the facts revision, the intent's
  revision); a moved store makes the next corpus from it
  (`Corpus::advance`); another realm or membership loads anew and
  replaces it. It allocates through mimalloc (C213), so vmmap's malloc
  zones read 0 for it and only dirty and footprint read it.
- **`acq-mcp`** (`crates/acquisition-mcp/src/server.rs`, `search`): the
  same `Holder`, the store and intent opened per call. rmcp 3.13 spawns
  a task for each request (`service.rs`, `spawn_service_task`), so calls
  run at once. The system's allocator.
- **`acq-desktop`** (`crates/acquisition-desktop/src/main.rs`, `Held`;
  `crates/acquisition-window/src/window.rs`): the window's own `Holder`,
  always of the league's realm and the live items, and beside it what
  C206 lets a window keep, the league's listing, its places counted
  under the query and the values its rows carry, each keyed by the
  corpus's basis. The window, the facts and the intent stand behind one
  lock, and an ask runs whole under it. Its membership never changes, so
  only a changed store (an advance) or a league of another realm (a
  whole load; these worlds hold one realm) makes it load again: it has
  no reload phase, and its 40 landings are its loads again. The system's
  allocator.
- **Whether a search overlaps a load.** In `acq web` and `acq-mcp` the
  holder's lock is held while a corpus is checked, advanced or loaded and
  let go before it is answered over: an ask that already has its corpus
  answers over it while another request loads, and every ask that comes
  during the load waits for it. In the desktop window an ask runs whole
  under one lock, and it reads the store in parts at one basis, reading
  again whole where the store moves between them (`corpus::reread`).
  `worst` stages each of the doubling's 33 landings so the order is
  known (`resident.py`, `stage`): `named` asked again and again, the
  example let go once one has been in flight 20 ms, its record seen in
  the store 14 to 22 ms after (`PRAGMA data_version` on a connection that
  only reads), `empty` sent at that moment, which makes the program load,
  and `named` asked on until both have answered; each ask's start and end
  by the driver's clock are in the reading. The example's own load of
  the same landing runs on the machine meanwhile, so each load's ask is
  slower than `alone`'s. At the whole load, in ms from the let-go:

  | Program | World | Record in | Load's ask | `named` in flight as it began | Next `named` |
  | --- | --- | ---: | ---: | ---: | ---: |
  | `acq web` | owner-1000000 | 18 | 18–2,412 | −20–134 | 134–2,532 |
  | `acq-mcp` | owner-1000000 | 21 | 21–2,519 | −21–55 | 55–2,577 |
  | `acq-desktop` | owner-1000000 | 22 | 22–4,802 | −20–4,604 | 4,604–5,048 |
  | `acq web` | w1000000 | 15 | 15–1,167 | −21–78 | 78–1,244 |
  | `acq-mcp` | w1000000 | 14 | 14–1,240 | −20–26 | 26–1,279 |
  | `acq-desktop` | w1000000 | 15 | 15–2,311 | −20–37 | 37–2,371 |

  In `acq web` and `acq-mcp` a `named` answered over the corpus before
  while the program made its whole load, at all 33 landings at both
  worlds: the one in flight took a `named`'s own time (152 to 159 ms,
  75 to 79, 97 to 102 and 46 to 48 across the landings), and the next,
  sent during the load, waited for it and was answered once it was made.
  The overlap is the load's first 12 to 116 ms, of 1.2 to 2.5 s: the
  worst these programs allow, since every ask after the record waits. In
  the window nothing answers while it loads. At `owner-1000000` the
  `named` in flight read the store as it moved and was made again over
  the new one, so it made the load itself (2,977 to 4,624 ms at every
  landing), and the load's ask waited for it and was then answered. At
  `w1000000` the `named` in flight was done in its own time (56 to 59
  ms; its reads were past by the record, an inference from its time), and
  the load's ask waited for it, then loaded. The window's worst is so a
  load with `named`'s answer made over it, under one lock, never beside
  it.
- **Corpora at once.** At most two in each: during an advance or a whole
  load the holder holds the corpus it makes the next from until the
  next is made, and an ask in flight keeps the one it was handed. The
  zones say one at rest: 294 to 301 MB allocated in `acq-mcp` at every
  landing and at the whole load at `owner-1000000`, against the
  corpus's 294 held. Footprint's peak says two for an instant at the
  whole load (689 and 825 MB in `acq-mcp`).

### The readings

In MB, dirty with what was swapped (none was), the footprint's peak in
brackets. "Held" is after the first search (the window's, after it was
stood in a league and laid out as one list); "after the asks" after the
asks' twelve turns. Reloads, landings and the worst give their most.
Row 5's example is beside each: its reloads' most, its landing beside
`empty` and idle, its worst beside `empty`, beside `named` and idle.

| Program | World | Held | After the asks | Reloads | Landing | Worst, alone | Worst, `named` asked | Whole load / advance, ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| example, row 5 | owner-1000000 | 415 B an item | – | 704 (455) | 733; idle 590 | 985; idle 900 (769) | 1,035 (901) | – |
| `acq web` | owner-1000000 | 467 (467) | 523 (532) | 530 (550) | 528 (528) | 795 (795) | 773 (836) | 2,108 / 740 |
| `acq-mcp` | owner-1000000 | 418 (453) | **1,074** (887) | 690 (456) | 565 (494) | 563 (689) | 730 (851) | 2,262 / 749 |
| `acq-desktop` | owner-1000000 | 643 (610) | **1,033** (1,046) | none | 961 (842) | 968 (887) | **1,288** (**1,258**) | 4,386 / 2,842 |
| example, row 5 | w1000000 | 445 B an item | – | 645 (419) | 458; idle 416 | 860; idle 807 (773) | 884 (850) | – |
| `acq web` | w1000000 | 434 (458) | 586 (599) | 536 (536) | 483 (501) | 803 (803) | 834 (834) | 986 / 69 |
| `acq-mcp` | w1000000 | 447 (447) | 710 (669) | 664 (448) | 464 (464) | 557 (825) | 617 (907) | 1,085 / 66 |
| `acq-desktop` | w1000000 | 549 (537) | 951 (928) | none | 768 (761) | 778 (**1,064**) | **1,181** (**1,379**) | 2,136 / 1,072 |

Each whole load is the doubling's 33rd landing, the one the example
marks whole, read as the program's search after it waited (`alone`):
two to three times an advance's median at `owner-1000000` and fifteen
times at `w1000000`, and at it the footprint's peak rises from the
landings' 528, 494 and 842 to 795, 689 and 887 at `owner-1000000`.

**The ceiling.** `owner-1000000` repeats one copy's tables 22.7 times;
counted once a copy they are 131 MB more (6.02 MB times 21.7, `measure.py
row owner-1000000 --out ~/.cache/acq-investigation/layout-5/final
--worlds ~/.cache/acq-investigation/steps/worlds --step 5`, its
ceiling line). Each reading at `owner-1000000` is so at the ceiling:
held 598, 549 and 774; after the asks 654, 1,205 and 1,164; the
reloads 661 and 821; a landing 659, 696 and 1,092; the worst alone 926,
694 and 1,099, and with `named` asked 904, 861 and 1,419, by dirty.

**What is over the bar is what the system's allocator keeps.** At each
reading over 1 GB the zones hold under half of it: `acq-mcp` after the
asks 369 MB allocated and "Malloc Large (empty)" 414 MB dirty; the
window after the asks 393 and 454, and at its worst with `named` asked
407 and 713 at `owner-1000000`, 415 and 652 at `w1000000`. The same asks with
`MallocLargeCache=0` in the environment read 399 (`acq-mcp`) and 419
(the window) after them, against 1,074 and 1,033: the large blocks an
ask frees, kept. `acq web`, on mimalloc, keeps none of that shape:
after the same asks it reads 523 and 586. Its held reading is 49 MB over
`acq-mcp`'s at `owner-1000000` (467 against 418), and it starts at 52
against 2, mimalloc's own and the server's.

The window holds more than `acq-mcp` at rest, by the zones 113 MB at
`owner-1000000` (407 against 294) and 53 at `w1000000` (410 against 357): its kept
listing, counts and values and its finder's tables (`find::warm`) are
what it holds beside the corpus, and no reading here tells them apart.

### The asks

Each the client's whole wait, the median of eleven after one untimed,
with the least and the most, in ms; row 5's on the crate's own choice
of workers beside it. A bar is met where the whole range is under it.

| Ask | example | `acq web` | `acq-mcp` | window | window, kept | example | `acq web` | `acq-mcp` | window | window, kept |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| | owner-1000000 | | | | | w1000000 | | | | |
| `empty` | 11.1 | 28.0 (27.3–30.6) | 14.5 (14.4–14.8) | **199 (197–203)** | **174 (169–187)** | 3.45 | 11.0 (10.5–11.5) | 6.0 (5.8–6.2) | 21.8 (21.5–22.6) | 15.5 (15.3–16.0) |
| `line` | 24.0 | 49.0 (48.4–50.4) | 25.6 (24.4–26.2) | **308 (305–310)** | **156 (154–159)** | 32.1 | 62.2 (59.1–63.8) | 32.7 (31.9–34.3) | **122 (120–123)** | 29.3 (29.0–31.2) |
| `total` | 32.5 | 68.1 (66.9–70.5) | 33.9 (33.3–34.1) | **317 (314–318)** | **160 (159–164)** | 45.6 | 95.4 (94.3–97.0) | 47.9 (46.8–53.1) | **151 (150–153)** | 39.2 (38.2–40.5) |
| `facts` | 23.8 | 47.6 (46.2–51.8) | 25.8 (25.5–27.1) | **353 (351–356)** | **166 (164–169)** | 17.5 | 36.4 (36.0–36.9) | 19.5 (19.1–19.9) | **103 (102–105)** | 21.3 (21.1–21.5) |
| `pattern` | 32.3 | 67.7 (66.1–77.5) | 34.1 (32.6–37.1) | **308 (303–311)** | **157 (154–161)** | 36.7 | 76.4 (74.8–79.3) | 37.8 (37.1–38.9) | **126 (124–127)** | 28.5 (28.1–29.2) |
| `counted` | 22.6 | 24.5 (24.1–27.0) | 24.6 (24.1–27.4) | cannot | | 13.4 | 15.9 (15.6–16.2) | 15.0 (14.8–15.6) | cannot | |
| `priced` | 3.40 | 10.5 (10.3–11.2) | 5.8 (5.7–5.9) | **239 (236–243)** | **142 (141–145)** | 4.19 | 12.8 (12.6–13.6) | 6.6 (6.3–6.9) | **120 (119–122)** | 13.6 (13.4–13.7) |
| `sorted` | 28.1 | 55.8 (55.0–56.7) | 29.7 (28.9–30.2) | **309 (307–313)** | **162 (159–163)** | 42.2 | 83.0 (81.0–84.6) | 43.7 (42.2–45.3) | **136 (134–136)** | 42.6 (41.4–43.1) |
| `named` | 69.4 | **140 (135–141)** | 69.2 (68.8–71.1) | **301 (299–303)** | **217 (215–220)** | 43.5 | 92.8 (90.6–95.1) | 46.1 (44.0–47.1) | 67.7 (67.2–69.7) | 53.7 (53.3–54.8) |
| `scoped` | 30.8 | cannot | **236 (234–241)** | cannot | | 7.67 | cannot | 35.4 (33.3–36.3) | cannot | |
| `one` | 0.00 | cannot | 2.2 (2.1–2.4) | cannot | | 0.03 | cannot | 1.3 (1.2–1.6) | cannot | |

Every ask through `acq web` and `acq-mcp` matched what the example's
matched (`counted` aside, which matches every item). The window's asks are of
the league it stands in, the one holding most items: 978,137 of
1,000,002 at `owner-1000000` (`priced` matched all 11,270), every item
at `w1000000`.

**What the window cannot ask.** Its equal of an ask is the query box's
text (`Edit` of the input `query`), with a column's head clicked for an
order (`Order`, `name` or the value), the list laid out as one list
(`By::Item`). `counted` it cannot ask: the window counts places under
the query, never a key. `scoped` and `one` it cannot ask alone: every
ask counts each place of the league under its query before it draws a
stretch, so no ask of it is the search over named places. "Kept" is
the same ask sent again at once, which the window answers from what it
kept under that basis (the listing, the counted places, the values),
drawing the rows anew. `acq web` cannot ask `scoped` or `one`: its form
names no places (C204), and a request scoped to some is refused there.

**What of a wait over 100 ms is the search** (the `sample` phase, at
`owner-1000000`, samples at 1 ms over ten seconds of the ask asked
again and again):

- `acq web`'s `named`, 151 ms under the sampler: of 7,320 samples under
  its handler, 6,942 are the search crate's, and 3,463 of those are the
  table's first block (`cut`), which answers the same request again over
  the same corpus. The page asks the search twice for every rows ask: the
  search's own is 3,479 of 7,320, a share of the wait of about 72 ms,
  as the example's 69.4. Its
  every other rows ask is the example's twice over at both worlds (1.9 to
  2.5 times), and `counted`, which draws no table, is the example's.
- `acq-mcp`'s `scoped`, 265 ms under the sampler: the request names
  75,010 places, and of 43 asks' 11.4 s, 1,879 samples are under the
  tool's handler and 1,184 of them the search, 12% of the ten seconds,
  about 31 ms an ask, as the
  example's 30.8; the rest is reading the request, before the handler.
  At `w1000000`, with 10,000 places, the wait is 35.4 against 7.67.
- The window's `line` kept, 177 ms: of 6,893 samples under its ask,
  6,169 are the store's read of the leagues it holds
  (`acquisition_store::leagues_held_in`, a query run at every ask,
  `Window::answer`'s `leagues`), and 682 the search, about 18 ms. Its
  `named` kept, 241 ms: 4,542 the leagues' read and 2,542 the search,
  about 86 ms. The read of the leagues is what `w1000000` (one league,
  10,000 places) does not pay: its kept asks are 13.6 to 53.7 ms.
- The window's evaluated asks, `line` and `named` by turns so it keeps
  neither (`sample --ask evaluated`): at `owner-1000000` 33 asks, 304
  to 363 ms under the sampler; of 6,917 samples under its ask, 3,474 are
  the search's, about 105 ms an ask, 3,151 the leagues' read, and within
  the ask 1,889 count the places under the query (`Counted::of`, the
  search's frames in it counted as the search's too) and 756 make the
  rows' values (`Values::of`). At `w1000000` 100 asks, 65 to 170 ms; of
  6,450 samples, 5,752 the search's, about 58 ms an ask, 425 the
  leagues' read, 2,178 the places counted, 1,434 the values. The sampler
  gives the two asks' average, not each one's.

**Differences from the example over a tenth, and the reading that
explains each.**

- `acq web`'s rows asks, 1.9 to 2.5 times: the second search of the
  table's block, read by the sampler above. Its held, 467 against 415
  B an item and the server's own: mimalloc and the server (52 MB
  before any search). Its reloads 530 against 704 and its landings 528
  against 733: mimalloc keeps no large blocks of the system's shape
  (zones unread, no "Malloc Large (empty)").
- `acq-mcp`'s `empty`, `priced` and `one`: a call's own cost, about 2
  ms, which `one` reads alone (2.2 against 0.00); `scoped`, the request's
  size (above). After the asks, 1,074: the large cache (414 MB empty;
  399 with it off). Its worst alone, 563 against the example's idle 900:
  the example's `--idle` keeps the corpus before each landing held to
  the reading, and the program lets it go once the next is made (zones
  301 at the whole load, one corpus).
- The window: its asks, the leagues' read at every ask and the places
  counted (above); its landing, worst and after the asks, the large
  cache (385 to 713 MB empty; 419 after the asks with it off); its held,
  the window's own holdings beside the corpus, not told apart.

### For each program

- **`acq web` holds C229's memory**, at the floor and at the ceiling:
  its most is 834 MB, at `w1000000` with `named` answering over the
  corpus before as the whole load began (795 and 803 the whole load
  alone at the two worlds), 926 at the ceiling, its footprint's peak
  836. **Its time holds
  for the search and not for its client's wait at one ask**: `named` at
  `owner-1000000` waits 135 to 141 ms, 40 over, because the page asks
  the search twice; the search itself is about 70 ms. Every other wait is
  under 100, `total` at `w1000000` by 3 (94.3 to 97.0). **After #568
  (below) its JSON answers hold C229's time at both worlds**: `named`
  66 to 71 ms at `owner-1000000`, every ask's most 71; the page drawn
  in a browser still asks the search twice, not read.
- **`acq-mcp` holds C229's time**: every search under 100 ms;
  `scoped`'s wait at `owner-1000000`, 234 to 241 ms, is the request of
  75,010 places read, and its search about 31 ms. **Its memory holds at the
  floor in every reading but one**: after the asks at `owner-1000000`,
  1,074 MB, 74 over (7%), and 1,205 at the ceiling, all of the excess
  the system's allocator keeping freed large blocks (399 with its large
  cache off). Its worst, `named` answering as the whole load began, 730
  (861 at the ceiling), peak 907. A near miss of the simple kind: the
  program holds one corpus. **On mimalloc (#569, below) it holds C229's
  memory in every reading at both worlds**: its most 816 MB, at its
  worst with `named` asked, its footprint's peak 825, and no ask's
  median more than 5% slower than on the system's. Its asks after #567
  and #568, which change none of its code, are as they were.
- **`acq-desktop` does not hold C229.** Memory: 1,033 after the asks and
  1,288 at its worst at `owner-1000000` (1,419 at the ceiling), at an
  advance whose `named` made the load, 1,181 at its worst at `w1000000`
  with a peak of 1,379, the excess again the
  allocator's large cache (419 with it off). Time: no ask under 100 ms
  at `owner-1000000` (142 to 353), the most of a kept ask's wait the
  store's read of the leagues at every ask, not the search; an evaluated
  ask's search is about 105 ms there, `line` and `named` averaged, so
  the search of at least one is over the bar, the places counted again
  under the query most of it. At `w1000000` five of eight evaluated
  asks wait over 100 (103 to 152), every kept one under, and the
  evaluated search is about 58 ms, the two averaged: the wait over the
  bar there is not told apart as the search's. Both are
  findings for steps of their own (#565): the read of the leagues once a
  basis, and the allocator. **On mimalloc (#569, below) its memory holds
  at both worlds**: its most 746 MB, at its worst with `named` asked,
  its footprint's peak 909; its time is as it was, every ask's median
  0.81 to 1.04 of the system's. **After #567 (below) a kept ask holds
  C229's time at both worlds** (1.5 to 75 ms) and an evaluated one
  waits half what it did at `owner-1000000`, 57 to 182 ms; **its time
  still does not hold**: six of eight evaluated asks over 100 at
  `owner-1000000` and four at `w1000000` (106 to 139), each wait the
  query matched three times, not the store. Its held and after the
  asks are as they were.

### The allocator, both ways (#569)

`acq-mcp` and `acq-desktop` read again on the system's allocator and on
mimalloc, declared in each program's `main.rs` as `acq` declares it
(C213, as it now stands). Taken on 2026-12-15 at `d63376069`, from two
clones of the tree under `~/.cache/acq-investigation/issue-569/` (`sys`
as it stood, `mi` with the two declarations), each built with the
driver's `BUILD`, over APFS clones of `steps/worlds/owner-1000000` and
`w1000000`, one per world and allocator, each reading alone under
`caffeinate -i`, the load average's first figure 1.17 to 2.00 across 46
readings, nothing swapped, every exit 0. The driver is
`audits/corpus-memory-2026-12/resident.py` with its `--idle`, its
readings under `issue-569/readings-{sys,mi}` (the phases as above, at
each world `acq-mcp`'s then the window's, each allocator's in turn) and
`issue-569/readings2-{sys,mi}` (the asks taken again after them). In
zsh, from each clone's root, `B=~/.cache/acq-investigation/issue-569`:

```sh
resident() { python3 -I audits/corpus-memory-2026-12/resident.py "$@"; }
resident $program asks    $B/worlds-$build/$world --out $B/readings-$build --idle 120   # and readings2-
resident $program reload  $B/worlds-$build/$world --out $B/readings-$build   # mcp alone
resident $program landing $B/worlds-$build/$world --out $B/readings-$build
resident $program alone   $B/worlds-$build/$world --out $B/readings-$build
resident $program worst   $B/worlds-$build/$world --out $B/readings-$build
```

In MB, dirty with what was swapped, the phase's footprint peak in
brackets; "Idle" is two minutes after the asks with no ask. The
mimalloc build's held, after-the-asks and idle are its second take
(`readings2-mi`): its first load at each world found no derivation
kept for its build, since `Cargo.lock` is an input of the search's
build name and the declaration moves it, so it derived anew (the last
point below). The system's second take held within 12 MB of its first,
and after the asks within 2 MB but the window's at `owner-1000000`
(969 against 1,074).

| Program | World | Allocator | Held | After the asks | Idle | Reloads | Landing | Worst, alone | Worst, `named` asked | Peak |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `acq-mcp` | owner-1000000 | system | 420 (459) | **1,074** (876) | **1,074** | 701 (457) | 572 (498) | 590 (749) | 734 (825) | 876 |
| `acq-mcp` | owner-1000000 | mimalloc | 405 (405) | 619 (660) | 458 | 647 (647) | 502 (502) | 513 (825) | 816 (816) | 825 |
| `acq-desktop` | owner-1000000 | system | 648 (624) | **1,074** (**1,061**) | 798 | none | **1,288** (**1,228**) | 988 (854) | **1,288** (**1,213**) | **1,228** |
| `acq-desktop` | owner-1000000 | mimalloc | 558 (559) | 645 (699) | 493 | none | 663 (667) | 672 (900) | 746 (909) | 909 |
| `acq-mcp` | w1000000 | system | 447 (447) | 698 (652) | 698 | 683 (449) | 463 (463) | 561 (824) | 618 (906) | 906 |
| `acq-mcp` | w1000000 | mimalloc | 419 (419) | 631 (631) | 479 | 575 (576) | 505 (520) | 803 (803) | 814 (814) | 814 |
| `acq-desktop` | w1000000 | system | 548 (535) | 951 (925) | 743 | none | **1,001** (996) | 783 (**1,080**) | **1,181** (**1,364**) | **1,364** |
| `acq-desktop` | w1000000 | mimalloc | 497 (497) | 631 (641) | 471 | none | 514 (518) | 564 (822) | 587 (843) | 843 |

- **The system's readings are layout-6's again**, within 41 MB at every
  cell but the window's landing (1,288 against 961 at `owner-1000000`,
  1,001 against 768 at `w1000000`): what the large cache keeps at a
  landing differs between takes. After the asks "Malloc Large (empty)"
  held 434 and 508 MB at `owner-1000000`, 220 and 436 at `w1000000`.
- **On mimalloc no reading of either program is over 1 GB**, the peaks
  included. Its held reads 13 to 90 MB under the system's. It reads
  more than the system's where a whole load holds two corpora at once:
  `acq-mcp`'s worst alone at `w1000000` (803 against 561, the peak 803
  against 824) and its worst with `named` asked (816 and 814 against
  734 and 618); mimalloc keeps the first corpus's pages dirty until it
  uses them again, where the system's returns some of them.
- **Idle.** mimalloc gives back by the reading begun ten seconds after
  the asks' reading (`acq-mcp` 619 to 458 and 631 to 479, its second
  takes; the window 645 to 493 and 631 to 471 in the takes the table
  gives, 670 to 497 and 648 to 472 in its second) and then holds what
  it holds through two minutes. The system's allocator gave
  back at idle in some takes and not in others: `acq-mcp` at
  `owner-1000000` held 1,074 for two minutes in both takes; at
  `w1000000` 700 fell to 516 after a minute in one take and stood at 698
  in the other; the window fell at ten seconds by 100 to 280 MB, and in
  the second takes again within two minutes, to 423 and 659. A sitting longer than two
  minutes was not read.
- **The asks** (medians of eleven, mimalloc's over the system's):
  `acq-mcp` 0.92 to 1.04 in the first takes and 0.91 to 1.05 in the
  second at both worlds, the most `empty` at `w1000000` (6.2 to 6.5
  ms); the window's evaluated asks 0.81 to 1.02, its kept 0.89 to 1.04.
  A whole load: `acq-mcp` 2,247 to 2,104 ms and 1,102 to 981, the window
  4,386 to 4,186 and 2,132 to 2,008; an advance's median 744 to 729, 66
  to 66, 2,829 to 2,785 and 1,068 to 1,061; a reload's median 8,547 to
  7,415 and 7,287 to 6,104.
- **The first load with no derivation kept** (a fresh clone of
  `owner-1000000` with its `derived` file taken away, `acq-mcp asks`,
  under `readings-cold-{sys,mi}`) is over 1 GB on either allocator: held
  815 (peak 1,443) on the system's and 1,396 (1,387) on mimalloc, after
  the asks 1,181 and 923, idle 1,024 and 652, the load 29.7 and 26.9 s.
  A user meets it once a build and a store; it is the derivation's, not
  the allocator's, and C229 counts a program that has replaced its
  corpus many times.

What it decides: `acq-mcp` and the desktop window allocate through
mimalloc (C213), and the daemon, which holds no corpus, keeps its
system's.

### After #567 and #568

The window reads the leagues it offers with its listing, once a basis
(#567, `819db273f`), and `acq web` makes a table's first block only
for the page it draws, not for a JSON answer (#568, `fb55502fc`). Taken
on 2026-12-15, before at `2b3cacbd9` (a clone of the tree under
`~/.cache/acq-investigation/issue-567/before`) and after at
`74ea4284c`, each from the driver's `BUILD`, over APFS clones of
`steps/worlds/owner-1000000` and `w1000000` under `issue-567/worlds`,
one per world for both builds, each reading alone under `caffeinate
-i`, the load average's first figure 1.77 to 1.99 across 18 readings,
every exit 0. Each build's first search at a world derived anew (its
build name moved), so each world's `sample` went first and the `asks`
after it. In zsh, from each tree's root, `B=~/.cache/acq-investigation/issue-567`,
`side` `before` then `after`:

```sh
resident() { caffeinate -i python3 -I audits/corpus-memory-2026-12/resident.py "$@"; }
resident desktop sample $B/worlds/$world --out $B/readings-$side --ask evaluated
resident desktop asks   $B/worlds/$world --out $B/readings-$side
resident web     sample $B/worlds/$world --out $B/readings-$side --ask named
resident web     asks   $B/worlds/$world --out $B/readings-$side
resident mcp     asks   $B/worlds/$world --out $B/readings-after   # after alone: its code is as it was
```

Each the client's whole wait, the median of eleven with the least and
the most, in ms, before then after:

| Ask | `acq web` | window | window, kept | `acq web` | window | window, kept |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| | owner-1000000 | | | w1000000 | | |
| `empty` | 27.2 (26.9–27.5) → 14.6 (14.2–14.9) | 197 (194–202) → 56.9 (55.4–57.9) | 170 (167–179) → 29.5 (29.4–30.0) | 10.9 (10.4–13.2) → 6.6 (6.2–7.3) | 21.4 (20.5–21.9) → 14.8 (14.5–16.0) | 14.6 (14.3–14.8) → 8.5 (8.1–8.7) |
| `line` | 48.0 (47.3–48.8) → 24.0 (23.6–24.4) | 282 (276–296) → **140 (139–143)** | 151 (151–168) → 14.7 (14.0–14.9) | 62.9 (60.3–64.8) → 31.2 (29.9–32.3) | 111 (110–121) → **106 (103–107)** | 28.3 (27.1–29.0) → 22.5 (21.3–23.0) |
| `total` | 66.3 (65.7–68.9) → 33.7 (32.8–33.8) | 295 (292–327) → **156 (155–157)** | 158 (156–177) → 19.4 (19.0–19.6) | 96.3 (95.0–97.4) → 49.3 (48.2–50.4) | 147 (145–148) → **139 (138–140)** | 38.3 (37.3–38.9) → 31.4 (30.4–32.0) |
| `facts` | 46.2 (45.6–47.0) → 23.3 (23.1–23.6) | 322 (316–357) → **182 (180–183)** | 162 (160–186) → 22.6 (22.3–23.1) | 36.2 (36.0–36.8) → 18.5 (18.1–18.6) | 91.5 (90.7–92.3) → 85.6 (84.5–90.0) | 18.9 (18.8–19.2) → 12.6 (12.5–13.9) |
| `pattern` | 67.8 (66.1–68.7) → 33.2 (31.7–34.9) | 292 (286–313) → **148 (146–150)** | 154 (151–167) → 15.0 (14.5–16.1) | 75.3 (74.6–78.1) → 38.7 (37.7–39.8) | 121 (119–123) → **114 (112–117)** | 29.3 (28.8–30.9) → 22.6 (22.4–22.8) |
| `counted` | 24.2 (24.1–25.0) → 23.7 (23.5–24.3) | cannot | | 15.6 (15.3–17.0) → 15.5 (15.3–15.8) | cannot | |
| `priced` | 10.3 (10.1–10.7) → 5.9 (5.8–6.2) | 220 (217–226) → 80.0 (79.6–81.4) | 143 (140–147) → 1.5 (1.4–1.6) | 12.7 (12.4–13.1) → 7.0 (6.7–7.1) | 97.3 (96.7–98.9) → 92.2 (90.9–93.7) | 12.8 (12.6–12.9) → 6.3 (6.2–6.7) |
| `sorted` | 55.1 (54.5–55.2) → 27.8 (27.6–28.5) | 283 (280–295) → **143 (141–146)** | 159 (155–161) → 18.3 (17.9–18.7) | 83.0 (81.3–85.0) → 42.6 (40.9–44.2) | 124 (123–124) → **117 (116–118)** | 40.4 (39.5–41.4) → 34.8 (33.3–35.3) |
| `named` | 137 (136–139) → 68.4 (66.4–70.9) | 285 (281–295) → **145 (144–147)** | 214 (211–221) → 75.1 (73.7–75.8) | 91.0 (90.0–92.9) → 46.5 (44.3–49.2) | 64.9 (62.9–65.8) → 57.8 (57.2–59.3) | 52.2 (51.8–53.8) → 46.2 (46.1–47.8) |

`acq-mcp`, after alone: at `owner-1000000` 5.4 (`priced`) to 67.6
(`named`, 66.7–69.4), `scoped` 213 (212–218), `one` 1.7; at `w1000000`
6.1 (`empty`) to 48.0 (`total`, 47.2–49.1), `scoped` 32.4 (30.8–33.1),
`one` 1.2: within a few ms of layout-6's at every ask. The window's
held and after the asks (dirty, the footprint's peak in brackets): at
`owner-1000000` 546 (553) and 659 (689) before, 546 (552) and 653 (679)
after; at `w1000000` 508 (508) and 619 (623) before, 518 (518) and 623
(645) after. Keeping the leagues costs nothing a reading tells apart.

**What the samples say** (samples under each program's handler, at
about 1.4 ms over ten seconds; the window's handler holds 99% of its
asking thread's samples, so its shares are shares of the wait):

- The window's evaluated asks at `owner-1000000`, before: 36 asks, 322
  ms median under the sampler, of 6,900 samples 3,367 the leagues' read
  and 3,353 the search's. After: 70 asks, 166 ms median, of 6,911
  samples none the leagues' read and 6,559 the search's. The same
  6,911 split by the window's three calls, none of which runs inside
  another, each counted with the search it asks and the work it does
  around it: 3,197 (46%) the places counted under the query
  (`Counted::of`), 2,131 (31%) the rows of the list's one stretch
  (`outline::rows`), 1,506 (22%) the values its rows carry
  (`Values::of`), and 77 the rest of the answer. At `w1000000` the
  leagues' read was 455 of 6,558 before and is none after; the search
  6,362 of 6,559, and the same 6,559 by the calls 2,262 counted, 1,557
  values, and 2,740 the rows with the rest of the answer.
- **The window's evaluated search is the query matched three times**:
  once to count each place of the league (`HeldPlaces::asked`), once
  over every counted place with no row (`Values::queried`, limit 0),
  for the list of values the search would give the query, and once for
  the stretch's rows, ordered, 40 of them. Each is another product of
  the search's one view an evaluation (`acquisition_search::answer`),
  and each is kept apart so a scroll, an order or a column asks only
  what it changed (the counts under the query, the values under the
  order and the columns, the rows never kept). None is the same thing
  computed twice, so none is cut here: making them one evaluation is a
  change to the search crate's API. Averaged over `line` and `named`
  it is about 94 ms an ask at `owner-1000000` (samples over asks, as
  above), 53 at `w1000000`.
- **The matching is the smaller part of those three calls** (the same
  samples, tallied by frame after the series closed, each frame counted
  once on a path). At `owner-1000000`, of 6,911: the matching itself
  (`answer::matching`) 1,175 (17%), being 458 under the counting, 468
  under the values and 249 under the rows; the places document outside
  its matching 2,648 (38%), nearly all of it placing matches in the
  listing's 75,332 places (`Listing::placed`); ordering the rows 1,078
  (16%); the rest of the values' answer 1,028 (15%) and of the rows'
  797 (12%). At `w1000000`, of 6,559: the matching 2,826 (43%; 1,014,
  1,049 and 763), the places document outside it 1,097, ordering the
  rows 1,558. So one matching in place of three would take about a
  tenth off the window's evaluated wait at the owner's shape and about
  a quarter at the synthetic one (inferred from these shares, not
  built). The owner-shaped million holds 75,332 places because it is
  the owner's 3,362 repeated; what the window waits there is mostly
  what it does for each place.
- `acq web`'s `named` at `owner-1000000`: before, 77 asks, 147 ms under
  the sampler, of 7,252 samples 7,191 the search's and 3,593 the table's
  block (`cut`); after, 152 asks, 74 ms, of 7,154 samples 7,034 the
  search's and none the block. At `w1000000` before 111 asks, 103 ms,
  3,553 of 7,169 the block; after 214 asks, 53 ms, none.

**What #568 leaves.** The driver asks `acq web` for JSON, as an agent
does, and a JSON answer now asks the search once. A page drawn in a
browser still asks twice: its answer (ten rows) and its table's first
block (fifty rows from the order's first, each carrying its item) are
two views of one request, and the search gives one view an evaluation.
Its wait was not read; by inference it is the JSON's wait before, about
twice the search. A place page asks at least twice for each place it
draws (`window_request` of one row, then its block). One evaluation for both
needs the search to answer several windows of one evaluated order, an
API change the owner rules.

### Linux and Windows, read once

The design's decision 11 reads the two other systems once and records
them, with no bar. The owner's test machines did not answer, so the
programs were read on GitHub's hosted runners, by a workflow of its own
on a scratch branch (`measure/platforms-565`, cut from `2b3cacbd9`, so
before #567 and #568; runs 49557268823 and 49578348039, the second
tabled here), over the synthetic million alone, made on the runner by
`measure.py`'s `world` step: the owner's items were on no runner. The
driver is `resident.py`, whose two readers ran there for the first
time; what it needed is `4458dfa77` (a path on another drive) and
`20b139dcf` (a world made where there is no `wait4`).

Neither count is macOS's dirty bytes, so a figure here is not held to
a figure above:

- **Linux** (`ubuntu-latest`, 4 virtual cores, 16 GB): held is
  `smaps_rollup`'s `Private_Dirty` with `Swap` (0 throughout), the
  peak `VmHWM`, the resident set's high-water mark. Most of the held
  pages are transparent huge pages (442 of 468 MB in `acq web`'s held
  reading), each counted whole.
- **Windows** (`windows-latest`, 2 cores and 4 threads, 17 GB): held
  is the private bytes (`PrivateMemorySize64`), which is commit charge
  whether resident or not, so it can exceed the peak, the peak working
  set (`PeakWorkingSet64`). It keeps no load average, so its readings
  were not settled.

MB, the peak in brackets:

| System | Program | Held | After the asks | Idle 60 s | Reloads' most | A whole load's most |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Linux | `acq web` | 479 (501) | 540 (570) | 455 | 493 (515) | 816 (837) |
| Linux | `acq-mcp` | 444 (462) | 565 (614) | 474 | 527 (545) | 817 (835) |
| Linux | `acq-desktop` | 512 (528) | 562 (606) | 489 | none | 539 (855) |
| Windows | `acq web` | 480 (450) | 589 (535) | 471 | 520 (479) | 534 (811) |
| Windows | `acq-mcp` | 451 (425) | 534 (576) | 463 | 563 (501) | 542 (813) |
| Windows | `acq-desktop` | 528 (502) | 589 (580) | 491 | none | 552 (785) |

- **Memory: every warm reading on both systems is under 1 GB**, by its
  own count, in both runs; the two runs agree within about 40 MB but
  for `acq-mcp`'s whole load on Windows, whose most read 858 in the
  first and 542 in the second.
- **The first load of a store with no kept file is over**, as on this
  Mac: in the first run `acq web` held 1,234 MB on Linux and 1,246 on
  Windows after a first search of 27.6 and 42 s, and 595 and 716 after
  its asks. The second run wrote the kept file first.
- **Time is no verdict there.** A hosted runner's cores are few and
  shared: `acq-mcp`'s `empty` waits 22.0 ms (16.6 to 22.9) on Linux and
  19.0 (17.9 to 26.4) on Windows where this Mac's waits 6, its `line`
  143 and 140 against 32.7, its `total` 196 and 216, and the first
  run's Linux runner was half again as fast as the second's. No
  program misbehaved on either system, and nothing was written to
  stderr or a log.
- **Not read:** the programs after #567 and #568; a machine a person
  uses, which the owner's own Linux and Windows machines would be.

## Where the series ends

C229 asks that a resident program hold a million items of the owner's
stash mix within 1 GB, its reloads counted, and answer a search of them
within 100 ms. Read on the three programs that stay resident, on this
Mac, at the last commits of the series:

| | Before the series (the example, row 0) | `acq web` | `acq-mcp` | `acq-desktop` |
| --- | ---: | ---: | ---: | ---: |
| Held, MB | 6,870 | 467 | 405 | 558 |
| After its asks, MB | not read | 523 | 619 | 645 |
| At its most, through a whole load, MB | 12,885 (its reloads) | 795 | 816 | 746 |
| Ordering a million items by name, the client's wait, ms | 910 (the search alone) | 68 (a JSON answer) | 68 | 145 |

- **Memory holds in each**, at the floor and with the vocabulary
  counted once a copy (131 MB more at the owner's shape), on mimalloc,
  which all three now allocate through (C213, #569).
- **The search holds in each**: every ask the yardstick times is under
  100 ms on the workers a program runs (row 5), the slowest ordering a
  million items by name.

What is recorded as an edge, with no machinery built for it:

1. **On one worker** four asks read 101 to 120 ms (row 5). The
   design's bar for step 5 was one thread; the programs run several.
2. **The first load of a million items with no kept file**, once a
   build and a store, peaks at about 1.4 GB for about half a minute on
   either allocator and on every system read. It is the derivation's.
3. **What a user waits can be more than one search.** A page of
   `acq web` drawn in a browser evaluates its request twice (#568), and
   the window's evaluated asks wait 57 to 182 ms at the owner's shape.
   The window matches an evaluated ask three times, but the matching
   is 17% of that wait; most of it is work done for each of the
   world's 75,332 places and the ordering of the rows ("After #567 and
   #568"). Several views of one evaluation, a change to the search
   crate's public API, would halve the page's search (inferred) and
   take about a tenth off the window's; it is the owner's to rule on
   (#570).
4. **The example's own worst**, a whole load beside `named`, still
   reads about 1 GB (row 5: 1,035 dirty, peak 901). The example keeps
   its last corpus through a load; no program does.

At the owner's own 44,103 items each of these is some milliseconds or
megabytes: a warm one-shot `acq` is 98 ms (row 5), where it was 104
before the layout (row 0), and ordering every item by name 4.8 ms
where it was 24.5.

## The worlds

- **owner**: the owner's copy at `~/.cache/acq-investigation/owner`,
  refreshed since the first record (`audits/corpus-memory-2026-12/`):
  44,103 live pc items in 3,362 locations, its intent with them. No
  responses are kept with it, so it lands no tab.
- **owner-1000000**: the copy's live pc items repeated 23 times, the
  last copy cut at a location: 1,000,002 items in 75,332 locations with
  items (79,347 fetched), made through the store's own ingest
  (`measure.py world owner-<n>`). Every copy after the first has ids of
  its own and the copy's vocabulary: its tables are a floor, and its
  shape is fair for everything else. It carries no intent, so it has no
  manual price (over one copy, `priced` matched 490 where the copy
  matches 554, the 64 its intent prices), and no removed item, so its
  "Gone" is 0.
- **w1000000**: `tools/ask-times.py`'s generator at a million: 1,447
  distinct icons for 1,194 distinct bases (#557), counted from its
  `responses.jsonl`. Its prices stay as the generator makes them, and
  the layout must not pay for them: every fourth item carries a price
  note, and the eighth of the items whose tab is public each hold a
  price of their own, because a price names the statement it came from
  (`PriceOf::from`, `crates/acquisition-search/src/price.rs`), and a
  note's statement is `item/<id>`, the item's own; a price from a tab's
  name is `tab/pc/<id>`, one for the tab's items. That is read from
  the code; the distinct prices were not counted here.

## What row 0 does not say

- Not run: `walk`, `savings`, `vocab`, `sweep` and `mcp` (the first
  record holds them, and no step is judged by them; `layout-0`'s "Not
  in scope"); a timed run on Linux or Windows (the design's decision
  11 reads them once, at step 5).
- At the millions' reloads vmmap counted 4,080 and 3,436 MB swapped
  (compressed) at the reading where dirty was at its most: dirty leaves
  those pages out, so it under-reads there, and the cell says so.
- "Held" and "Id index" are one process's readings; a load and an ask
  are medians with their ranges, and a difference smaller than a range
  is none.
- The id index's zones (140 to 215 B an item) and its dirty (43 to 107)
  differ: dirty counts pages, and an index can land on pages already
  dirty. The first `Corpus::shown` after it, which makes the category
  tables, is read at its own checkpoint (`shown`) and is in no cell.
