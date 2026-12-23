#!/bin/bash
# walk.sh DIR [LEAGUE]: how far a new player gets at the terminal, as numbers.
#
# From an empty mock world made under DIR (which must not exist), it does only
# what the tool's own last answer says to do next, and prints the count.
#   - A person's goal is `acq search`. They first type `acq`, then the goal.
#   - A next step is a line `next: acq ...`, or else the first `acq ...` in
#     backticks in the answer. It is run as printed: 0 characters composed.
#   - An answer that says items were added sends the person to the goal.
#   - An answer that names no next step sends the person to the goal; when the
#     goal names none either, the ANSWERS ALONE have stopped, and that step is
#     printed. The person then goes back, once, to the help printed at step 1
#     and picks `acq refresh --plan` from it (the one choice written into this
#     script; it is checked to be in the help). If that leads nowhere: STOPPED.
#   - A command no answer has printed whole is composed: all its characters
#     count, once (a repeat is the shell's up-arrow).
#   - With LEAGUE, a printed line naming Standard is edited to LEAGUE and the
#     edited name's characters count, as does `acq leagues`, which names it.
# The sign-in is approved by script at the mock, as its default account: one
# click for a person, no characters. Requests are the mock daemon's send
# journal, every method, the sign-in's two included.
# WALK_BIN names the directory of acq and acqd; WALK_TOOLS that of mock_world.py.
set -u
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
[ $# -ge 1 ] || { sed -n '2,/^set -u/p' "$0"; exit 2; }
[ -e "$1" ] && { echo "walk.sh: $1 exists; name a directory that does not" >&2; exit 2; }
mkdir -p "$1"
exec python3 -I - "$(cd "$1" && pwd)" "${WALK_BIN:-$(dirname "$(git -C "$here" rev-parse --path-format=absolute --git-common-dir)")/runs/overnight-2026-12-22/bin}" \
  "${WALK_TOOLS:-$(git -C "$here" rev-parse --show-toplevel)/tools}" "${2:-}" <<'PY'
import glob, json, os, re, subprocess, sys, time
world, bindir, tools, league = sys.argv[1:5]
ACQ, MW = os.path.join(os.path.realpath(bindir), "acq"), os.path.join(tools, "mock_world.py")
GOAL, FROM_HELP, LIMIT = "acq search", "acq refresh --plan", 25
heard, typed, composed, steps, clicks = "", set(), [], [], 0

def in_world(*argv):
    p = subprocess.run([sys.executable, "-I", MW, "run", world, "--", *argv], stdin=subprocess.DEVNULL,
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=180)
    return p.returncode, p.stdout

def offers(text):
    lines = re.findall(r"^\s*next: `?(acq [^`\n]*)", text, re.M)
    return [o.strip() for o in lines + re.findall(r"`(acq [^`\n]+)`", text)]

def run(cmd, why, edited=0):
    global heard, clicks
    if edited: composed.append((f"{league} (in the printed line)", edited))
    elif cmd not in typed and cmd not in offers(heard): composed.append((cmd, len(cmd)))
    typed.add(cmd)
    if cmd == "acq auth":
        code, out = in_world(sys.executable, "-I", MW, "login", ACQ); clicks += 1
    else:
        code, out = in_world("bash", "-c", f'acq() {{ "{ACQ}" "$@"; }}; {cmd}')
    heard += out
    steps.append((cmd, why, code))
    with open(os.path.join(world, "transcript.txt"), "a") as f: f.write(f"$ {cmd}\n{out}[exit {code}]\n\n")
    return out

start, helped, stopped, alone, items = time.monotonic(), False, "", "", 0
try:
    run("acq", "the person's first word"); cmd, why, edited = "acq auth", "named in the help", 0
    while True:
        if len(steps) >= LIMIT: stopped = f"after {LIMIT} commands"; break
        out = run(cmd, why, edited); edited = 0
        shown = re.search(r"^total\s+(\d+) match", out, re.M)
        if cmd == GOAL and shown and int(shown[1]) and re.search(r"^rows ", out, re.M): items = int(shown[1]); break
        nexts = offers(out)
        got = re.search(r"^changed: \+(\d+) added", out, re.M)
        if got: items = int(got[1]); break
        if re.search(r"^changed: \+\d+ added", out, re.M): cmd, why = GOAL, "the answer says items were added"
        elif nexts and nexts[0] != cmd:
            cmd, why = nexts[0], "printed by the answer before"
            if league and "policy set" in cmd and '"Standard"' in cmd:
                run("acq leagues", "to learn the league's name")
                cmd, why, edited = cmd.replace('"Standard"', f'"{league}"'), "printed, then edited", len(league)
        elif cmd != GOAL: cmd, why = GOAL, "the answer named no next step"
        else:
            here = f"step {len(steps)}, `{cmd}` (after {steps[-2][0]!r}): the answer names no next step"
            alone = alone or here
            if helped or FROM_HELP not in offers(heard): stopped = here; break
            helped, cmd, why = True, FROM_HELP, "picked from the help of step 1"
    secs = time.monotonic() - start
finally:
    in_world(ACQ, "daemon", "stop")
sends = [r for p in glob.glob(world + "/logs/**/sends.jsonl", recursive=True) for r in map(json.loads, open(p)) if "method" in r]
for i, (c, w, code) in enumerate(steps, 1): print(f"{i:3}  {c}   [{w}; exit {code}]")
print(f"reached an item:        {'yes, ' + str(items) + ' shown by ' + GOAL if items else 'NO'}")
print(f"commands run:           {len(steps)}   (and {clicks} click in the browser)")
print(f"characters composed:    {sum(n for _, n in composed)}   ({', '.join(f'{c!r} {n}' for c, n in composed)})")
print(f"requests to the mock:   {len(sends)}   ({', '.join(f'{m} {sum(r["method"] == m for r in sends)}' for m in sorted({r['method'] for r in sends}))})")
print(f"seconds:                {secs:.1f}")
print(f"answers alone stop at:  {alone or 'nowhere'}")
print(f"walk stopped at:        {stopped or 'nowhere'}")
sys.exit(0 if items else 1)
PY
