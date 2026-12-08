import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""The one path classifier used by every script in this directory.

classify(path) takes a repository path as it looks AFTER the 2026-10-12 root
swap (workspace at the root).  For trees before the swap, call
classify_tree_path(path, preswap=True): the 'spikes/rust-playground/' prefix is
stripped; anything outside it is 'pre-swap-other'.
"""
import re

SPIKE = "spikes/rust-playground/"
CLASSES = ["product", "tests", "examples", "tools", "rulings", "entry", "road",
           "briefs", "reviews", "audits", "records", "userdocs", "generated-data",
           "lockfile", "other"]
ALL_CLASSES = CLASSES + ["pre-swap-other"]

ENTRY_ROOT = {"AGENTS.md", "CLAUDE.md", "GLOSSARY.md", "REVIEW-CHECKLIST.md",
              "TESTING-NOTES.md", "CONTRIBUTING.md",
              "CONTEXT.md"}               # CONTEXT.md: the pre-reset entry file
RECORDS_ROOT = {"HISTORY.md", "RUN-LEDGER.md", "SEAT-LEDGER.md", "LIVE-TESTING.md"}
USERDOCS_ROOT = {"README.md", "CLI-REFERENCE.md", "MCP-REFERENCE.md", "SECURITY.md",
                 "SURFACES.md", "CLI-GUIDE.md"}
ROAD_ROOT = {"NETWORK-CLEANUP.md", "DAEMON-SPLIT-SLICE.md", "PRICING-SLICE.md",
             "REFRESH-SLICE.md", "SEARCH-SLICE.md"}   # pre-swap slice papers
TOOLS_ROOT = {"clippy.toml", "deny.toml", "about.hbs", "about.toml", "rust-toolchain.toml",
              "Cargo.toml", ".gitignore", ".gitattributes", "rustfmt.toml", ".rustfmt.toml"}
TOOLS_PREFIX = ("tools/", ".github/", ".githooks/", ".cargo/", ".config/")

def _crate_class(rest, path):
    """rest = path after 'crates/<name>/'."""
    seg = rest.split("/")
    first = seg[0]
    base = seg[-1]
    if first in ("tests", "unit"):
        return "tests"
    if first == "examples":
        return "examples"
    if first == "reference":
        return "generated-data"     # embedded/loaded data tables
    if first == "src":
        inner = seg[1:]
        if any(s == "tests" for s in inner[:-1]) or base in ("tests.rs",) \
           or re.fullmatch(r"(.+_tests?|tests?_.+)\.rs", base):
            return "tests"
        if base == "mock-items.json":
            return "generated-data"
        return "product"
    # Cargo.toml, build.rs, digest.rs, anything else directly in the crate
    return "tools"

def classify(path):
    if path.startswith("crates/"):
        parts = path.split("/", 2)
        if len(parts) < 3:
            return "other"
        return _crate_class(parts[2], path)
    if path.startswith("decisions/"):
        return "rulings"
    if path.startswith(".claude/skills/"):
        return "entry"
    if path.startswith(".claude/"):
        return "tools"
    if path.startswith("roadmap/briefs/"):
        return "briefs"
    if path.startswith("roadmap/reviews/"):
        return "reviews"
    if path.startswith("roadmap/"):
        return "road"
    if path.startswith("audits/"):
        return "audits"
    if path.startswith("search/"):
        if "/data/" in path:
            return "generated-data"
        return "records"
    if path.startswith("docs/") or path.startswith("brainstorming-notes/"):
        return "records"
    if path.startswith(TOOLS_PREFIX):
        return "tools"
    if "/" not in path:
        if path in ENTRY_ROOT: return "entry"
        if path in RECORDS_ROOT: return "records"
        if path in USERDOCS_ROOT: return "userdocs"
        if path in ROAD_ROOT: return "road"
        if path in TOOLS_ROOT: return "tools"
        if path == "Cargo.lock": return "lockfile"
    return "other"

def classify_tree_path(path, preswap):
    if preswap:
        if not path.startswith(SPIKE):
            return "pre-swap-other"
        path = path[len(SPIKE):]
    return classify(path)
