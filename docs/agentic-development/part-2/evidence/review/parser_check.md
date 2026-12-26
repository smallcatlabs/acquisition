# Parser check: 20 review answers read by hand

Sample: `scripts/sample_parser_check.py`, seed 404, 20 of 608 answers
(list in `parser_check_sample.tsv`), drawn before reading.

| file | kind | parsed | by hand | agree |
|---|---|---|---|---|
| 4-full-1-form-abyssal-a8225297 | build | P3=3 | 3 P3 | yes |
| poe2-prep-brief-9df29bc6 | brief | untagged 6 | 6 (2 "changes", 4 "wording") | yes |
| 103-fixes-1812c6e5 | fixes | P2=1 P3=1 | same | yes |
| t5-r4-brief-135b3231 | brief | untagged 12 | 12 | yes |
| 4-full-1-form-editor-brief-f05dd546 | brief | untagged 6 | 6 | yes |
| 4-full-1-form-editor-fixes-a6acf78c | fixes | 0 | "Findings: none" | yes |
| frontends-417-929d484b | build | P2=1 | 1 P2 | yes |
| 4-full-1-saved-brief-775f0388 | brief | untagged 2 | 2 | yes |
| p82-bfd3a410 | build | untagged 1 | 1 marked "Low" (no P tag) | yes |
| 4-full-1-form-landing-brief-800c594c | brief | untagged 4 | 5 | **no**: a bullet containing "none" in its first 110 chars is dropped by the exclusion rule |
| 151-stuck-verdict-fixes-68cb9448 | fixes | P2=1 | 1 P2 | yes |
| simpler-daemon-0-brief-28b0c3fa | brief | P3=1, untagged 0 | 8 brief findings (7 changes, 1 wording), no P tag | **no**: the brief's own prediction "P3" read as a severity tag; the file's 8 findings vanish |
| 4-full-1-form-design-brief-22337d17 | brief | untagged 7 | 7 | yes |
| t5-r5c-fixes-dc935b07 | fixes | 0 | none | yes |
| 108-client-env-d94fbe04 | build | untagged 1 | 1 "Low" | yes |
| 4-full-1-step6-values-1ab468eb | build | P2=1 P3=3 | same | yes |
| web-step6-seat-079b0200 | build | P2=2 | same | yes |
| 52-fixes-3795e6ec | fixes | 0 | none | yes |
| 63-fixes-1b4d5e85 | fixes | P3=1 | same | yes |
| 4-full-1-step6-check-45f45de7 | build | P2=2 | same | yes |

Result: every one of the 13 build and fix answers is counted exactly
(P-tags and zero). 2 of the 7 brief answers are wrong: one by one item,
one wholly (a brief that discusses predictions named P1 to P4). Only 2
brief answers in the whole table carry P tags
(`simpler-daemon-0-brief`, `transport-seam-3-brief`), so the damage is
confined. Early build answers marked "Low/Medium/High" instead of
P1-P3 fall into `untagged`; they are invisible to any P-count.

What I lean on: P-counts of build and fix answers. What I do not lean
on: the brief untagged count beyond plus or minus one per file.
