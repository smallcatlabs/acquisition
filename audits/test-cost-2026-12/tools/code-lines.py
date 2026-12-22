#!/usr/bin/env python3
"""Compiled test lines, before and after, as this record counts them
(`reports/support-code.md`, "Sizes are lines of code"; `plan.md`, section
1): every line of a Rust test file, and the lines of code among them,
which are those neither blank nor all comment.

    python3 -I code-lines.py BEFORE AFTER GROUP=FILE[,FILE...] ...

Each FILE is read at both commits with `git show`, a file absent at one
counting nothing there. `FILE:name+name` counts only the test functions
named, doc comments and attributes included, as `inventory.py` bounds one.
"""
import re, subprocess, sys


def text(commit, path):
    r = subprocess.run(['git', 'show', f'{commit}:{path}'], capture_output=True, text=True)
    return r.stdout.split('\n')[:-1] if r.returncode == 0 else []


def only(lines, names):
    out = []
    for at, line in enumerate(lines):
        m = re.match(r'^fn (\w+)', line)
        if not m or m.group(1) not in names:
            continue
        start = at
        while start and lines[start - 1].startswith(('///', '#[')):
            start -= 1
        out += lines[start:lines.index('}', at) + 1]
    return out


def count(lines):
    code = [l for l in lines if l.strip() and not l.strip().startswith('//')]
    return len(lines), len(code)


def main(before, after, *groups):
    for group in groups:
        name, files = group.split('=', 1)
        total = [0, 0, 0, 0]
        print(f'{name}: file, lines before, after, code before, after')
        for file in files.split(','):
            path, _, names = file.partition(':')
            row = []
            for commit in (before, after):
                lines = text(commit, path)
                row.append(count(only(lines, names.split('+')) if names else lines))
            (lb, cb), (la, ca) = row
            print(f'  {path}{" (" + str(len(names.split("+"))) + " tests)" if names else ""}: {lb} {la} {cb} {ca}')
            total = [a + b for a, b in zip(total, (lb, la, cb, ca))]
        lb, la, cb, ca = total
        print(f'  total: lines {lb} -> {la} ({(la - lb) / lb:+.0%}), code {cb} -> {ca} ({(ca - cb) / cb:+.0%})')


if __name__ == '__main__':
    main(*sys.argv[1:])
