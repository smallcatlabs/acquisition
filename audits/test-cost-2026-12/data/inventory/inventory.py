#!/usr/bin/env python3
"""One row per test function in the workspace, with what a script can
count of it: where it is, how long it is, how long it ran, and a few
things its text shows. The judged columns (what a test protects, how it
knows the right answer) are not here: they need a reader, and
`reports/inventory-first-cut.md` defines them.

Usage, from the repository's root:

    python3 -I audits/test-cost-2026-12/data/inventory/inventory.py \
        [--timings NEXTEST_LOG] OUT.csv

A test is a function under `#[test]` or `#[tokio::test]`. The tree is
rustfmt'd, so a function ends at the first later line that is its own
indentation followed by `}`; its lines include the doc comment and the
attributes above it. A case loop is one test, never its rows. NEXTEST_LOG
is the output of a `cargo nextest run`, whose `PASS [ 1.234s]` lines give
each test's seconds; tests of one name in one crate share a time.

The text columns are crude on purpose and are signals, not verdicts:
`named_for_ruling` is a name beginning `c<digits>_`; `cites_ruling` is
`C<digits>` anywhere in the doc or the body; `loops_over_table` is a
`for ... in [` or over a thing called cases, rows or table;
`uses_golden` is the word golden, fixture or snapshot outside a string;
`text_share` is the part of the body's characters inside string
literals. Support code is every line of a test-only file that is in no
test function.
"""
import collections, csv, re, subprocess, sys

ATTR = re.compile(r'^(\s*)#\[(?:tokio::)?test\b')
FN = re.compile(r'^(\s*)(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn\s+(\w+)')
STR = re.compile(r'r#*"(?:.|\n)*?"#*|"(?:\\.|[^"\\])*"')
TABLE = re.compile(r'\bfor\b[^;{]*\bin\b\s*(?:\[|&\[|cases|rows|table|CASES|ROWS|\w+\(\))')


def tests_of(path):
    lines = open(path, encoding='utf-8', errors='replace').read().split('\n')
    out, i = [], 0
    while i < len(lines):
        if not ATTR.match(lines[i]):
            i += 1
            continue
        j, doc = i - 1, []
        while j >= 0 and lines[j].strip().startswith(('///', '#[')):
            if lines[j].strip().startswith('///'):
                doc.insert(0, lines[j].strip()[3:].strip())
            j -= 1
        k = i
        while k < len(lines) and not FN.match(lines[k]):
            k += 1
        if k >= len(lines):
            break
        indent, name = FN.match(lines[k]).groups()
        end = k
        while end < len(lines) and lines[end] != indent + '}':
            end += 1
        if end >= len(lines):
            end = k
        out.append((k + 1, name, ' '.join(doc), end - j, '\n'.join(lines[k:end + 1])))
        i = end + 1
    return out, len(lines)


def where(path):
    if '/src/' not in path:
        return 'integration'
    inside = path.split('/src/')[1]
    return 'src-tests' if 'tests/' in inside or inside.startswith('tests') else 'inline'


def main(argv):
    timings = {}
    if argv and argv[0] == '--timings':
        for line in open(argv[1], errors='replace'):
            m = re.search(r'PASS \[\s*([\d.]+)s\]\s+\(\s*\d+/\d+\)\s+(\S+)\s+(\S+)', line)
            if m:
                timings[(m.group(2).split('::')[0], m.group(3).split('::')[-1])] = float(m.group(1))
        argv = argv[2:]
    files = subprocess.run(['git', 'ls-files', 'crates/*.rs'], capture_output=True, text=True).stdout.split()
    rows, support = [], collections.Counter()
    for path in files:
        tests, total = tests_of(path)
        crate = path.split('/')[1]
        if where(path) != 'inline' and ('/tests/' in path or where(path) == 'src-tests'):
            support[crate] += total - sum(t[3] for t in tests)
        for line, name, doc, n, body in tests:
            bare = STR.sub('""', body)
            seconds = timings.get((crate, name))
            rows.append(dict(
                crate=crate.replace('acquisition-', ''), file=path, line=line, name=name, lines=n,
                where=where(path), seconds='' if seconds is None else f'{seconds:.3f}',
                named_for_ruling=int(bool(re.match(r'^c\d+_', name))),
                cites_ruling=int(bool(re.search(r'\bC\d{1,3}\b', doc + body))),
                loops_over_table=int(bool(TABLE.search(bare))),
                uses_golden=int(bool(re.search(r'golden|fixture|snapshot', bare, re.I))),
                asserts=len(re.findall(r'\bassert\w*!', bare)),
                text_share=f'{sum(len(m.group(0)) for m in STR.finditer(body)) / max(1, len(body)):.2f}'))
    with open(argv[0], 'w', newline='') as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0]))
        w.writeheader()
        w.writerows(rows)
    print(f'{len(rows)} tests in {len({r["file"] for r in rows})} files, '
          f'{sum(r["lines"] for r in rows)} lines in tests, '
          f'{sum(support.values())} lines of support code in test-only files')
    for crate, n in support.most_common():
        print(f'  support code, {crate}: {n}')


if __name__ == '__main__':
    main(sys.argv[1:])
