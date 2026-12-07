#!/usr/bin/env python3
"""Sample the repo tree at dates; measure governance prose, Rust, tools.
Read-only: uses git ls-tree / cat-file only. Caches per-blob analysis."""
import ast, json, os, re, subprocess, sys, statistics

REPO = "."  # run from the tree's root
OUT = "out"  # a scratch directory outside the tree
CACHE = os.path.join(OUT, "blobcache.json")

def git(*a):
    return subprocess.run(["git", "-C", REPO, *a], capture_output=True, text=True, check=True).stdout

cache = json.load(open(CACHE)) if os.path.exists(CACHE) else {}
cat = subprocess.Popen(["git", "-C", REPO, "cat-file", "--batch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)

def blob(sha):
    cat.stdin.write((sha + "\n").encode()); cat.stdin.flush()
    hdr = cat.stdout.readline().split()
    n = int(hdr[2]); data = cat.stdout.read(n); cat.stdout.read(1)
    return data.decode("utf-8", "replace")

def rust_analyse(text, path_is_test):
    r = dict(lines=0, blank=0, code=0, doc=0, cmt=0, code_b=0, doc_b=0, cmt_b=0,
             t_lines=0, t_code=0, t_doc=0, t_cmt=0, t_code_b=0, t_cmt_b=0, t_doc_b=0,
             docblocks=[], cmtblocks=[], cid_lines=0, cid_blk_b=0, t_cid_lines=0)
    in_test = path_is_test
    cur_doc = 0; cur_cmt = 0
    blk_b = 0; blk_c = False
    CID = re.compile(r"\bC\d{1,3}\b")
    for line in text.split("\n"):
        s = line.strip()
        if not in_test and s.startswith("#[cfg(test)]") and line.startswith("#"):
            in_test = True
        r["lines"] += 1
        if in_test: r["t_lines"] += 1
        b = len(line.encode()) + 1
        kind = "blank" if not s else ("doc" if s.startswith("///") or s.startswith("//!") else ("cmt" if s.startswith("//") else "code"))
        if kind == "doc": cur_doc += 1
        elif cur_doc: r["docblocks"].append(cur_doc); cur_doc = 0
        if kind == "cmt": cur_cmt += 1
        elif cur_cmt: r["cmtblocks"].append(cur_cmt); cur_cmt = 0
        if kind in ("doc", "cmt"):
            blk_b += b
            if CID.search(s):
                blk_c = True; r["cid_lines"] += 1
                if in_test: r["t_cid_lines"] += 1
        else:
            if blk_c: r["cid_blk_b"] += blk_b
            blk_b = 0; blk_c = False
        if kind == "blank": r["blank"] += 1; continue
        r[kind] += 1; r[kind + "_b"] += b
        if in_test: r["t_" + kind] += 1; r["t_" + kind + "_b"] += b
    if blk_c: r["cid_blk_b"] += blk_b
    if cur_doc: r["docblocks"].append(cur_doc)
    if cur_cmt: r["cmtblocks"].append(cur_cmt)
    return r

def script_analyse(text, is_py):
    r = dict(lines=0, blank=0, code=0, cmt=0, code_b=0, cmt_b=0)
    doclines = set()
    if is_py:
        try:
            tree = ast.parse(text)
            for node in ast.walk(tree):
                if isinstance(node, (ast.Module, ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef)):
                    body = getattr(node, "body", [])
                    if body and isinstance(body[0], ast.Expr) and isinstance(getattr(body[0], "value", None), ast.Constant) and isinstance(body[0].value.value, str):
                        for ln in range(body[0].lineno, body[0].end_lineno + 1):
                            doclines.add(ln)
        except Exception:
            pass
    for i, line in enumerate(text.split("\n"), 1):
        s = line.strip(); b = len(line.encode()) + 1
        r["lines"] += 1
        if not s: r["blank"] += 1
        elif (s.startswith("#") and not s.startswith("#!")) or i in doclines:
            r["cmt"] += 1; r["cmt_b"] += b
        else:
            r["code"] += 1; r["code_b"] += b
    return r

def md_analyse(text):
    """Registry counts: live entries, retired lines, not-doing lines; words."""
    live = retired = notdoing = 0
    sect = ""
    for line in text.split("\n"):
        if line.startswith("#"):
            sect = line.lower(); continue
        if not line.startswith("- "): continue
        if "retired" in sect: retired += 1
        elif "not doing" in sect or "parked" in sect or "deferred" in sect: notdoing += 1
        elif line.startswith("- **"): live += 1
    return dict(words=len(text.split()), live=live, retired=retired, notdoing=notdoing)

def entry_live(text):
    # cross-cutting bullets in AGENTS.md / CONTEXT.md
    n = 0; sect = ""
    for line in text.split("\n"):
        if line.startswith("#"): sect = line.lower(); continue
        if line.startswith("- **") and ("decision" in sect or "cross-cutting" in sect):
            n += 1
    return n

def first_section_bytes(text):
    # bytes of process.md up to the second '## ' heading
    parts = re.split(r"\n(?=## )", text)
    return len("\n".join(parts[:2]).encode())

def analysed(sha, key, fn):
    k = sha + ":" + key
    if k not in cache:
        cache[k] = fn(blob(sha))
    return cache[k]

def bucket(p):
    top = p.split("/")[0]
    name = p.split("/")[-1]
    if p in ("AGENTS.md", "CLAUDE.md", "CONTEXT.md"): return "entry"
    if top == "decisions": return "registry"
    if p == "roadmap/README.md": return "road"
    if p.startswith("roadmap/briefs/"): return "briefs"
    if p.startswith("roadmap/reviews/"): return "reviews"
    if top == "roadmap": return "roadmap_other"
    if top == "audits": return "audits"
    if p.startswith(".claude/skills/"): return "skills"
    if p in ("RUN-LEDGER.md", "SEAT-LEDGER.md", "HISTORY.md"): return "ledgers"
    if p in ("CLI-REFERENCE.md", "MCP-REFERENCE.md"): return "refs_gen"
    if "/" not in p and (name.endswith("-SLICE.md") or name == "NETWORK-CLEANUP.md"): return "briefs"
    if "/" not in p: return "root_other"
    if top == "docs": return "docs"
    if top == "search": return "search"
    if top == "brainstorming-notes": return "notes"
    return "other_md"

def sample(date, rev):
    ls = git("ls-tree", "-r", "-l", rev).splitlines()
    files = []
    for l in ls:
        meta, path = l.split("\t", 1)
        _, typ, sha, size = meta.split()
        if typ != "blob": continue
        files.append((path, sha, int(size)))
    paths = {p for p, _, _ in files}
    prefix = "spikes/rust-playground/" if "spikes/rust-playground/Cargo.toml" in paths and "crates/acquisition-daemon/Cargo.toml" not in paths and "Cargo.toml" not in paths else ""
    row = dict(date=date, rev=rev[:8], layout="spike" if prefix else "root")
    md = {}; mdw = {}
    audits_all = 0
    rs = dict(files=0, lines=0, blank=0, code=0, doc=0, cmt=0, code_b=0, doc_b=0, cmt_b=0,
              t_lines=0, t_code=0, t_doc=0, t_cmt=0, t_code_b=0, t_cmt_b=0, t_doc_b=0,
              cid_lines=0, cid_blk_b=0, t_cid_lines=0)
    docblocks = []; cmtblocks = []
    tools = dict(sh_code=0, sh_cmt=0, py_code=0, py_cmt=0, sh_code_b=0, sh_cmt_b=0, py_code_b=0, py_cmt_b=0)
    per = {}
    reg = dict(live=0, retired=0, notdoing=0, entry_live=0)
    always = 0
    breakers = 0; skills = 0; gate_stages = 0; checks = {}
    for path, sha, size in files:
        if prefix:
            if path.startswith(prefix): rel = path[len(prefix):]
            elif path in ("docs/design/network-ground-truth.md", "docs/design/trade-ground-truth.md"): rel = path
            else: continue
        else:
            rel = path
        if rel.startswith("target/"): continue
        if rel.startswith("audits/"): audits_all += size
        if rel.endswith(".md"):
            b = bucket(rel)
            md[b] = md.get(b, 0) + size
            m = analysed(sha, "md", md_analyse)
            mdw[b] = mdw.get(b, 0) + m["words"]
            if b == "registry":
                reg["live"] += m["live"]; reg["retired"] += m["retired"]; reg["notdoing"] += m["notdoing"]
            if rel in ("AGENTS.md", "CONTEXT.md"):
                reg["entry_live"] += analysed(sha, "entrylive", entry_live)
                always += size
            if rel == "README.md" and date < "2026-10-20": always += size
            if rel == "decisions/process.md" and date >= "2026-10-20":
                always += analysed(sha, "first", first_section_bytes)
            if rel.startswith(".claude/skills/") and rel.endswith("SKILL.md"): skills += 1
        elif rel.endswith(".rs"):
            segs = rel.split("/")
            is_test = any(s in ("tests", "unit", "benches") for s in segs[:-1]) or segs[-1] in ("tests.rs",) or segs[-1].endswith("_tests.rs")
            r = analysed(sha, "rs2" + ("T" if is_test else "P"), lambda t: rust_analyse(t, is_test))
            rs["files"] += 1
            for k in rs:
                if k != "files": rs[k] += r[k]
            docblocks += r["docblocks"]; cmtblocks += r["cmtblocks"]
        elif rel.startswith("tools/") and rel.count("/") == 1 and (rel.endswith(".sh") or rel.endswith(".py")):
            is_py = rel.endswith(".py")
            r = analysed(sha, "sc1", lambda t: script_analyse(t, is_py))
            k = "py" if is_py else "sh"
            tools[k + "_code"] += r["code"]; tools[k + "_cmt"] += r["cmt"]
            tools[k + "_code_b"] += r["code_b"]; tools[k + "_cmt_b"] += r["cmt_b"]
            name = rel.split("/")[1]
            if name in ("docs-check.sh", "arch-check.sh", "gate.sh", "bothy.py"):
                per[name] = (r["code"], r["cmt"])
            if name.endswith("-breakers.sh"): breakers += 1
            if name in ("docs-check.sh", "arch-check.sh"):
                t = blob(sha) if (sha + ":checks") not in cache else None
                if t is not None:
                    hdr = t.split("\n")[:200]
                    nums = set(); retired_n = 0
                    for h in hdr:
                        mm = re.match(r"^#\s{1,4}(\d{1,2})\.\s+(.*)", h)
                        if mm:
                            nums.add(int(mm.group(1)))
                            if mm.group(2).lower().startswith("retired"): retired_n += 1
                    cache[sha + ":checks"] = [len(nums), max(nums) if nums else 0, retired_n]
                checks[name] = cache[sha + ":checks"]
            if name == "gate.sh":
                if (sha + ":stages") not in cache:
                    mm = re.search(r"^names=\(([^)]*)\)", blob(sha), re.M)
                    cache[sha + ":stages"] = len(mm.group(1).split()) if mm else -1
                gate_stages = cache[sha + ":stages"]
    for b in ("entry", "registry", "road", "roadmap_other", "briefs", "reviews", "audits", "skills", "ledgers",
              "root_other", "refs_gen", "docs", "search", "notes", "other_md"):
        row["md_" + b] = md.get(b, 0)
    row["audits_allbytes"] = audits_all
    row["always_read"] = always
    row.update({"rs_" + k: v for k, v in rs.items()})
    def pct(xs, q):
        if not xs: return 0
        xs = sorted(xs); return xs[min(len(xs) - 1, int(q * len(xs)))]
    row["docblk_n"] = len(docblocks)
    row["docblk_mean"] = round(statistics.mean(docblocks), 2) if docblocks else 0
    row["docblk_p90"] = pct(docblocks, 0.9)
    row["cmtblk_n"] = len(cmtblocks)
    row["cmtblk_mean"] = round(statistics.mean(cmtblocks), 2) if cmtblocks else 0
    row["cmtblk_p90"] = pct(cmtblocks, 0.9)
    row.update(tools)
    for n in ("docs-check.sh", "arch-check.sh", "gate.sh", "bothy.py"):
        c, m = per.get(n, (0, 0)); key = n.split(".")[0].replace("-", "_")
        row[key + "_code"] = c; row[key + "_cmt"] = m
    row["docs_check_checks"] = checks.get("docs-check.sh", [0, 0, 0])[0]
    row["arch_check_checks"] = checks.get("arch-check.sh", [0, 0, 0])[1]
    row["arch_check_retired"] = checks.get("arch-check.sh", [0, 0, 0])[2]
    row.update({"reg_" + k: v for k, v in reg.items()})
    row["gate_stages"] = gate_stages; row["breakers"] = breakers; row["skills"] = skills
    row["words_total_md"] = sum(mdw.values())
    return row

def main():
    dates = sys.argv[1:]
    rows = []
    for d in dates:
        rev = git("rev-list", "-1", "--first-parent", "--before=" + d + " 23:59:59", "main").strip()
        rows.append(sample(d, rev))
        print(d, rev[:8], file=sys.stderr)
    json.dump(cache, open(CACHE, "w"))
    keys = list(rows[0].keys())
    with open(os.path.join(OUT, "tree_series_raw.tsv"), "w") as f:
        f.write("\t".join(keys) + "\n")
        for r in rows: f.write("\t".join(str(r[k]) for k in keys) + "\n")

main()
