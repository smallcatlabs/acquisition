# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Split the time of a transcript window into parts, by the tool call each interval waits on.

Library and command. `python3 -I timeline.py SESSION_PREFIX START END` prints the split of one window.
Used by split_steps.py and split_qt.py.

The rule, per file (a top-level session file, or a subagent file of it), events sorted by time:
  events are: an assistant tool call (with its category), an assistant text block, a tool result,
  a background task's completion notice (tied to the tool call that started it), a message of the owner
  (origin.kind == human), and any other injected user record (a peer, a launch background, a notice).
  Each interval between consecutive events is given to:
  - next event is a tool result            -> the category of that tool call (cap 60 min, the rest 'idle')
  - next event is a background completion  -> the category of the tool that started it (cap 90 min)
  - next event is an owner message         -> 'owner_wait' (uncapped; the capped figure is also kept)
  - next event is an assistant tool call   -> that call's category (model time spent choosing it; cap 10 min)
  - next event is assistant text           -> 'talk' (cap 10 min)
  - next event is another injected record  -> 'wait_other' (a worker or peer reporting back; cap 60 min)
  Intervals over the cap are 'idle' beyond the cap.
Phase: once a build review's answer has come back in this file (a 'review_wait' interval ended by a
  review whose command does not name the brief prompt), later 'build', 'read_code' and 'checks' intervals
  become 'answer_review'; once a brief review has come back, later 'brief_write' becomes 'answer_review'.
Categories of a tool call: see cat_tool below. Copied records (uuid seen in an earlier file) are skipped.
Subagent files are split by the same rule; a parent's wait on a foreground subagent is 'delegate'.
What it cannot see: what the model was thinking about; a Bash command that both reads and writes is
  classed by its first matching rule; a long command that mixes the gate with a commit is 'checks'.
"""
import json, os, re, sys, glob, datetime as dt

S = WORK
FILES = os.path.join(os.environ["ACQ_TRANSCRIPTS"], "work/files.jsonl")

def ts(s):
    return dt.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp() if s else None

_files = None
def files_for(prefix):
    global _files
    if _files is None:
        _files = [json.loads(l) for l in open(FILES)]
    return [f for f in _files if f["sid"].startswith(prefix)]

RULES_PAT = re.compile(r"(AGENTS\.md|CLAUDE\.md|decisions/|roadmap/(?!reviews)|\.claude/skills|SKILL\.md|REVIEW-CHECKLIST|GLOSSARY|TESTING-NOTES|HISTORY\.md|LEDGER|docs/design|SURFACES\.md|bothy\.py (pack|show|list|cite)|gh issue (view|list)|gh api .*issues)")
REVIEW_READ_PAT = re.compile(r"roadmap/reviews/")
CODE_PAT = re.compile(r"(crates/|tools/|\.rs\b|Cargo\.toml|\.github/|\.githooks|\.config/|\.cargo/)")
RECORD_PAT = re.compile(r"(decisions/|AGENTS\.md|roadmap/|HISTORY\.md|LEDGER|REVIEW-CHECKLIST|GLOSSARY|TESTING-NOTES|audits/|docs/|search/|memory/|MEMORY\.md|side-session-notes|SEAT|\.claude/)")
USERDOC_PAT = re.compile(r"(README\.md|CLI-REFERENCE|MCP-REFERENCE|goldens/)")
CHECK_PAT = re.compile(r"(gate\.sh|cargo (build|test|nextest|clippy|doc|fmt|check|mutants|run)|docs-check|arch-check|trade-check|bothy\.py check|gh run (watch|view|list)|gh pr checks|breakers?\.sh|-breakers)")
RUNCHECK_PAT = re.compile(r"(^|[;&|(\s])(tools/gate\.sh|cargo (build|test|nextest|clippy|doc|fmt|check|mutants|run|insta)|(bash |sh )?tools/[\w-]+(-check|breakers)\.sh|python3? (-I )?tools/bothy\.py check|gh run (watch|view|list|rerun)|gh pr checks|cmake (--build|-S|-B)|ctest|ninja\b|make\b|clang-format|clang-tidy)")
WRITE_PAT = re.compile(r"(sed -i|perl -pi|>\s*[\w./~-]+|tee |cat <<|write_text|open\([^)]*['\"]w|apply_patch|git apply|\bmv |\bcp )", re.S)

def cat_path_write(p):
    if re.search(r"roadmap/briefs/", p): return "brief_write"
    if re.search(r"roadmap/reviews/", p): return "records"
    if USERDOC_PAT.search(p) and not re.search(r"roadmap/|decisions/", p): return "build"
    if RECORD_PAT.search(p): return "records"
    if CODE_PAT.search(p) or re.search(r"/(src|tests)/", p): return "build"
    if p.startswith("/tmp") or "/private/tmp" in p or "scratch" in p: return "notes"
    return "build"

def cat_path_read(p):
    if REVIEW_READ_PAT.search(p): return "read_review"
    if RULES_PAT.search(p): return "read_rules"
    if CODE_PAT.search(p) or re.search(r"/(src|tests)/", p): return "read_code"
    if USERDOC_PAT.search(p): return "read_code"
    return "read_other"

def cat_tool(name, inp):
    inp = inp or {}
    if name in ("Agent", "Task"):
        d = (inp.get("description", "") + " " + inp.get("prompt", "")[:400]).lower()
        if "review" in d and ("cold" in d or "outside" in d or "reviewer" in d): return "review_wait"
        return "delegate"
    if name.startswith("mcp__ccd_session") or name in ("SendMessage",): return "orchestrate"
    if name in ("Read", "NotebookRead"): return cat_path_read(inp.get("file_path", ""))
    if name in ("Grep", "Glob", "LS"): return cat_path_read(inp.get("path", "") or inp.get("pattern", ""))
    if name in ("Edit", "Write", "MultiEdit", "NotebookEdit"): return cat_path_write(inp.get("file_path", ""))
    if name == "Skill": return "read_rules"
    if name == "Bash":
        c = inp.get("command", "")
        if re.search(r"\bcodex\b", c) and not re.search(r"^\s*(cat|sed|grep|rg|ls|head|tail)\b", c):
            return "review_wait_brief" if re.search(r"BRIEF-REVIEW|The brief:", c) else "review_wait"
        if RUNCHECK_PAT.search(c): return "checks"
        if re.search(r"git (commit|push|tag|rebase|merge|cherry-pick|add|reset|stash|worktree|branch|checkout|switch|pull|fetch)|msg[\w-]*\.txt|COMMIT_MSG", c): return "commit"
        if re.search(r"gh issue (create|edit|close|comment|reopen)|gh label|gh pr (create|edit|merge|comment)", c): return "records"
        if re.search(r"(^|[;&|\s])(\./)?(target/\S*/)?(acq|acqd|acq-mcp|acq-desktop)\s", c): return "try_tool"
        if WRITE_PAT.search(c):
            m = re.search(r"(roadmap/briefs/[^\s'\"]+|roadmap/reviews/[^\s'\"]+|decisions/[^\s'\"]+|AGENTS\.md|HISTORY\.md|roadmap/[^\s'\"]+|crates/[^\s'\"]+|tools/[^\s'\"]+|[\w./-]+\.rs\b|README\.md|[\w-]+-REFERENCE\.md)", c)
            if m: return cat_path_write(m.group(1))
        if REVIEW_READ_PAT.search(c): return "read_review"
        if RULES_PAT.search(c): return "read_rules"
        if re.search(r"git (log|show|diff|status|blame|grep|rev-parse|ls-files)", c): return "read_code"
        if CODE_PAT.search(c): return "read_code"
        return "bash_other"
    if name in ("TodoWrite",) or name.startswith("mcp__ccd_turn") or name == "AskUserQuestion": return "talk"
    return "other"

CAPS = {"result": 3600, "notice": 5400, "assistant": 600, "other": 3600}

def load_events(path, seen, own_sid=None):
    ev = []
    for line in open(path, errors="replace"):
        try: r = json.loads(line)
        except Exception: continue
        t = r.get("type")
        if t not in ("user", "assistant", "system"): continue
        u = r.get("uuid")
        if u in seen: continue
        if own_sid and r.get("sessionId") and r.get("sessionId") != own_sid:
            continue
        seen.add(u)
        tt = ts(r.get("timestamp"))
        if tt is None: continue
        if t == "assistant":
            for b in (r.get("message", {}).get("content") or []):
                if not isinstance(b, dict): continue
                if b.get("type") == "tool_use":
                    ev.append((tt, "A_tool", b.get("id"), b.get("name"), b.get("input")))
                elif b.get("type") == "text":
                    ev.append((tt, "A_text", None, None, None))
        elif t == "user":
            c = r.get("message", {}).get("content")
            origin = (r.get("origin") or {}).get("kind")
            if isinstance(c, list) and any(isinstance(b, dict) and b.get("type") == "tool_result" for b in c):
                for b in c:
                    if isinstance(b, dict) and b.get("type") == "tool_result":
                        txt = json.dumps(b.get("content"))[:300]
                        ev.append((tt, "R", b.get("tool_use_id"), "bg" if "running in background" in txt else "", None))
                continue
            s = c if isinstance(c, str) else json.dumps(c)
            if origin == "human":
                ev.append((tt, "O", None, None, None))
            elif "<task-notification>" in s:
                m = re.search(r"<tool-use-id>([^<]+)</tool-use-id>", s)
                ev.append((tt, "N", m.group(1) if m else None, None, None))
            elif r.get("isMeta") or r.get("isCompactSummary"):
                continue
            else:
                ev.append((tt, "P", None, None, None))
    ev.sort(key=lambda e: e[0])
    return ev

def split_file(ev, start, end):
    """Return dict category -> seconds within [start, end], plus owner_wait_capped."""
    tools = {}
    out = {}
    post_build_review = post_brief_review = False
    def add(k, d):
        out[k] = out.get(k, 0) + d
    for e in ev:
        if e[1] == "A_tool":
            tools[e[2]] = cat_tool(e[3], e[4])
    for prev, nxt in zip(ev, ev[1:]):
        a, b = max(prev[0], start), min(nxt[0], end)
        if b <= a:
            # still update phase if the event is in window
            pass
        d = max(0.0, b - a)
        kind = nxt[1]
        if kind == "R":
            c = tools.get(nxt[2], "other"); cap = CAPS["result"]
        elif kind == "N":
            c = tools.get(nxt[2], "bg_other"); cap = CAPS["notice"]
        elif kind == "O":
            c = "owner_wait"; cap = None
        elif kind == "A_tool":
            c = tools.get(nxt[2], "other"); cap = CAPS["assistant"]
        elif kind == "A_text":
            c = "talk"; cap = CAPS["assistant"]
        else:
            c = "wait_other"; cap = CAPS["other"]
        if c == "review_wait_brief":
            c = "review_wait"; brief = True
        else:
            brief = False
        if post_build_review and c in ("build", "read_code", "checks", "try_tool"):
            c = "answer_review"
        if post_brief_review and c == "brief_write":
            c = "answer_review"
        if d > 0:
            if cap is None:
                add(c, d); add("owner_wait_capped60", min(d, 3600))
            else:
                add(c, min(d, cap))
                if d > cap: add("idle", d - cap)
        # phase change when a review result or notice arrives inside the window
        if kind in ("R", "N") and nxt[0] >= start and nxt[0] <= end and tools.get(nxt[2], "").startswith("review_wait") and not (kind == "R" and nxt[3] == "bg"):
            if tools.get(nxt[2]) == "review_wait_brief": post_brief_review = True
            else: post_build_review = True
    return out

def split_session(prefix, start, end, with_subagents=True):
    """Split one session's window. Returns (main_split, sub_split, owner_messages_ts)."""
    fs = files_for(prefix)
    seen = set()
    main = {}; sub = {}; owner = []
    for f in sorted(fs, key=lambda f: (f["agent"] is not None, f["first"] or 0)):
        if f["agent"] and not with_subagents: continue
        if (f["last"] or 0) < start or (f["first"] or 0) > end:
            # still mark seen uuids? copies only matter for overlapping files
            continue
        ev = load_events(f["path"], seen, None if f["agent"] else f["sid"])
        sp = split_file(ev, start, end)
        tgt = sub if f["agent"] else main
        for k, v in sp.items(): tgt[k] = tgt.get(k, 0) + v
        if not f["agent"]:
            owner += [e[0] for e in ev if e[1] == "O" and start <= e[0] <= end]
    return main, sub, owner

if __name__ == "__main__":
    p, a, b = sys.argv[1], ts(sys.argv[2]), ts(sys.argv[3])
    m, s, o = split_session(p, a, b)
    print("main", {k: round(v / 60, 1) for k, v in sorted(m.items())})
    print("sub", {k: round(v / 60, 1) for k, v in sorted(s.items())})
    print("owner messages", len(o))
