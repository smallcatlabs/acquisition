# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Breaker's second stand-in for 'something a user meets': the size of the tool's surface as its own generated
references state it, at the last commit authored in each ISO week (author date as written; history linear).
 cli_cmds    distinct `## ` headings in CLI-REFERENCE.md (each is a command or subcommand: `acq`, `acq auth`, ...)
 cli_flags   distinct (command, --long-flag) pairs: an option line in a command's help block starting with spaces and
             `-x, --flag` or `--flag`
 mcp_tools   distinct `### ` headings in MCP-REFERENCE.md (one per tool; `## ` before the layout used them, both read)
 web_routes  distinct `.route("/...")` or `.route(&at("/..."))` strings under crates/*/src (axum routes; the pages and the window) (the pages a browser can open)
 window_rs   lines of crates/acquisition-window/src/*.rs + crates/acquisition-desktop/src/**/*.{rs,js,html,css} (size, not features)
 mcp_params  distinct (tool, parameter) pairs: lines matching '- `name` (' inside a tool's `### ` section
 readme_tour lines in README.md that start with `acq ` or `$ acq ` inside code blocks (the tour's commands)
 page_assets .html/.js/.css files under crates/*/src (the web pages and the window's page)
 help_bytes  bytes of CLI-REFERENCE.md + MCP-REFERENCE.md (a rewording moves this; a new verb moves the counts)
Then per week: increments of each and, with transcripts weekly.tsv owner_hours (rust), increments per owner hour.
Flaws: a renamed verb counts as one gone and one new only if its heading changes; a flag removed and another added
nets to zero; a large feature that adds no verb or flag (a better search, a faster store, a page's layout) moves
nothing here; the window and pages have no generated reference. Run: python3 -I surface_count.py [E]"""
import subprocess, sys, re, csv, datetime as dt
E = sys.argv[1] if len(sys.argv) > 1 else os.environ["ACQ_REPO"]
S = WORK
def git(*a): return subprocess.run(["git", "-C", E] + list(a), capture_output=True, text=True).stdout
log = git("log", "--format=%H %aI", "2db7dc95")
last = {}
for line in reversed(log.splitlines()):  # oldest first, so later commits overwrite
    h, d = line.split(); y, w, _ = dt.date.fromisoformat(d[:10]).isocalendar(); last[f"{y}-W{w:02d}"] = h
weeks = [w for w in sorted(last) if "2026-W42" <= w <= "2026-W50"]
def show(h, p):
    r = subprocess.run(["git", "-C", E, "show", f"{h}:{p}"], capture_output=True, text=True); return r.stdout if r.returncode == 0 else ""
def counts(h):
    cli = show(h, "CLI-REFERENCE.md"); mcp = show(h, "MCP-REFERENCE.md"); rd = show(h, "README.md")
    heads = re.findall(r"^## (.+)$", cli, re.M)
    flags = set(); cur = None
    for line in cli.splitlines():
        m = re.match(r"^## (.+)$", line)
        if m: cur = m.group(1); continue
        m = re.match(r"^\s+(?:-\w, )?(--[a-z][\w-]*)", line)
        if m and cur: flags.add((cur, m.group(1)))
    tools = [t for t in re.findall(r"^#{2,3} `(.+?)`", mcp, re.M)]
    params = set(); cur = None
    for line in mcp.splitlines():
        m = re.match(r"^#{2,3} `(.+?)`", line)
        if m: cur = m.group(1); continue
        m = re.match(r"^\s*[-*] `(\w+)` \(", line)
        if m and cur: params.add((cur, m.group(1)))
    tour = 0; inblock = False
    for line in rd.splitlines():
        if line.startswith("```"): inblock = not inblock; continue
        if inblock and re.match(r"^\s*(\$ )?acq(-mcp|-desktop)?\b", line): tour += 1
    assets = [l for l in git("ls-tree", "-r", "--name-only", h, "crates").splitlines() if re.search(r"/src/.*\.(html|js|css)$", l)]
    web = git("grep", "-h", "-o", "-E", r'\.route\((&at\()?"/[^"]*"', h, "--", "crates/*/src/*")
    routes = set(re.findall(r'"(/[^"]*)"', web)); routes = {r for r in routes if not r.startswith("/assets")}
    wl = 0
    for f in git("ls-tree", "-r", "--name-only", h, "crates/acquisition-window/src", "crates/acquisition-desktop/src").splitlines():
        if re.search(r"\.(rs|js|html|css)$", f): wl += show(h, f).count("\n")
    return dict(web_routes=len(routes), window_lines=wl, cli_cmds=len(set(heads)), cli_flags=len(flags), mcp_tools=len(set(tools)), mcp_params=len(params),
                readme_tour=tour, page_assets=len(assets), help_bytes=len(cli.encode()) + len(mcp.encode()))
oh = {r["week"]: float(r["owner_hours"] or 0) for r in csv.DictReader(open(os.environ["ACQ_TRANSCRIPTS"] + "/weekly.tsv"), delimiter="\t") if r["repository"] == "rust"}
K = ["cli_cmds", "cli_flags", "mcp_tools", "mcp_params", "readme_tour", "page_assets", "web_routes", "window_lines", "help_bytes"]
rows = [(w, last[w][:8], counts(last[w])) for w in weeks]
o = open(EVIDENCE + "/trade/attack/surface_count.tsv", "w")
o.write("week\tcommit\t" + "\t".join(K) + "\towner_h\td_cmds\td_flags\td_tools\td_params\td_cmds_flags_tools_params\tper_owner_h\n")
prev = None
for w, h, c in rows:
    d = [c[k] - prev[k] if prev else "" for k in ("cli_cmds", "cli_flags", "mcp_tools", "mcp_params")]
    tot = sum(d) if prev else ""; h_ = oh.get(w, 0)
    o.write("\t".join(map(str, [w, h] + [c[k] for k in K] + [h_] + d + [tot, round(tot / h_, 2) if prev and h_ else ""])) + "\n")
    prev = c
o.close(); print(open(EVIDENCE + "/trade/attack/surface_count.tsv").read())
