#!/usr/bin/env python3
"""An upper bound, independent of any item sample, on the closed vocabulary of
strings a PoE1 item displays (acquisition issue #202).

Reads the pinned sibling clones (poe1 export, PathOfBuilding) and the
acquisition tree's reference tables and item-facts census, read only.
Run: python3 -I vocab.py [CLONES_DIR]   (default: the directory holding acquisition)
Prints one TSV row per vocabulary: name, distinct count, UTF-8 bytes, source.
"""
import collections, csv, glob, json, os, re, sys

CL = sys.argv[1] if len(sys.argv) > 1 else os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))))
D = os.path.join(CL, "poe1", "data")
ACQ = os.path.join(CL, "acquisition")
rows = []
union = set()


def load(p):
    with open(p, encoding="utf-8") as f:
        return json.load(f)


def nbytes(ss):
    return sum(len(s.encode("utf-8")) for s in ss)


def row(name, ss, src, add=True):
    ss = {s for s in ss if s}
    rows.append((name, len(ss), nbytes(ss), src))
    if add:
        union.update(ss)
    return ss


MARKUP = re.compile(r"\[([^\]|]*)\|([^\]]*)\]|\[([^\]|]*)\]")
def unmark(s):
    return MARKUP.sub(lambda m: m.group(2) if m.group(2) is not None else m.group(3), s)

PH = re.compile(r"\{(\d+)(?::[^}]*)?\}")
# index handlers that put a word, not a number, where the placeholder stands
WORDY = {"mod_value_to_item_class", "tree_expansion_jewel_passive", "display_indexable_support",
         "display_indexable_skill", "passive_hash", "affliction_reward_type", "weapon_tree_unique_base_type_name",
         "display_indexable_non_active_support", "alternate_tree_version_name", "alternate_tree_version_keystone",
         "pelagic_pearl_slot", "fishing_lure_type", "fishing_hook_type", "elder_guardian_index",
         "atlas_exile_citadel_index", "shaper_apparition_ability", "minion_doubling_type"}


def templates(path):
    """Each English translation string as displayed, every placeholder as its
    format ('#', '+#', '#%' ...), markup reduced to its display text."""
    whole, lines, wordy = set(), set(), set()
    handlers = collections.Counter()
    for e in load(path):
        for v in e.get("English", []):
            fmt = v.get("format") or []
            hs = v.get("index_handlers") or []
            def sub(m, fmt=fmt):
                i = int(m.group(1))
                f = fmt[i] if i < len(fmt) else "#"
                return "#" if f == "ignore" else f
            s = unmark(PH.sub(sub, v["string"]))
            whole.add(s)
            lines.update(s.split("\n"))
            for h in hs:
                for x in (h if isinstance(h, list) else [h]):
                    handlers[str(x)] += 1
                    if str(x) in WORDY:
                        wordy.add(s)
    return whole, lines, wordy, handlers


# 1. mod line templates
w, l, wd, hd = templates(os.path.join(D, "stat_translations.json"))
row("1a mod templates, stat_translations.json, whole (multi-line kept as one)", w, "poe1/data/stat_translations.json")
row("1b   same, split at newlines (one string per displayed line)", l, "poe1/data/stat_translations.json", add=False)
rows.append(("1c   of 1a, templates whose placeholder is a word (item class, passive, gem)", len(wd), nbytes(wd), "index_handlers"))
aw, al = set(w), set(l)
for p in sorted(glob.glob(os.path.join(D, "stat_translations", "*.json"))):
    a, b, _, _ = templates(p)
    aw |= a; al |= b
row("1d mod templates, all 48 stat translation files (adds skill/gem/atlas texts)", aw, "poe1/data/stat_translations{.json,/*.json}")
row("1e   same, split at newlines", al, "", add=False)

# cross-check: the census of observed lines (search/item-facts), normalised as census.py does
NUM = re.compile(r"(?<![\d#])[-+]?\d+(?:\.\d+)?")
def census_form(s):
    return NUM.sub("#", s.replace("+#", "#").replace("-#", "#")).replace("\n", "\\n")
mine = {census_form(s) for s in aw} | {census_form(s) for s in al}
TS = set()
for line in open(os.path.join(ACQ, "crates/acquisition-search/reference/trade-stats-v1.toml"), encoding="utf-8"):
    if line.startswith("texts"):
        TS.update(census_form(x) for x in json.loads(line.split("=", 1)[1]))
def raw_markup_forms():
    out = set()
    for pth in [os.path.join(D, "stat_translations.json")] + glob.glob(os.path.join(D, "stat_translations", "*.json")):
        for e in load(pth):
            for v in e.get("English", []):
                out.add(census_form(PH.sub("#", v["string"])))
    return out
mine |= raw_markup_forms()
seen, hit = 0, 0
miss = []
with open(os.path.join(ACQ, "search/item-facts/data/mod-templates.csv"), encoding="utf-8") as f:
    f.readline()  # the generated-by comment; later lines may start with '#' inside quoted examples
    rd = csv.reader(f)
    next(rd)
    for r in rd:
        seen += 1
        t = r[1].replace("+#", "#").replace("-#", "#")
        if t in mine or all(p in mine for p in t.split("\\n")):
            hit += 1
        else:
            miss.append((r[0], t, "on-pc-trade-site" if t in TS else "not-on-pc-trade-site"))
rows.append((f"1x census cross-check: observed templates covered {hit}/{seen}", hit, 0, "search/item-facts/data/mod-templates.csv"))
with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "census-misses.txt"), "w", encoding="utf-8") as f:
    for a, t, w in miss:
        f.write(f"{a}\t{w}\t{t}\n")
rows.append(("1z   of the misses, texts the PoE1 trade site lists", sum(1 for m in miss if m[2] == "on-pc-trade-site"), 0, "census-misses.txt"))
ts = set()
for line in open(os.path.join(ACQ, "crates/acquisition-search/reference/trade-stats-v1.toml"), encoding="utf-8"):
    if line.startswith("texts"):
        ts.update(json.loads(line.split("=", 1)[1]))
row("1y trade site stat texts (cross-check, not added)", ts, "acquisition-search/reference/trade-stats-v1.toml", add=False)

# 2. base names
bases = load(os.path.join(D, "base_items.json"))
row("2  base item names (all release states)", {b["name"] for b in bases.values()}, "poe1/data/base_items.json")
rel = {b["name"] for b in bases.values() if b.get("release_state") == "released"}
rows.append(("2a   released only", len(rel), nbytes(rel), "base_items.json release_state"))
bycls = collections.defaultdict(set)
for b in bases.values():
    bycls[b["item_class"]].add(b["name"])
with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "bases-by-class.tsv"), "w", encoding="utf-8") as f:
    for c, ns in sorted(bycls.items(), key=lambda x: -len(x[1])):
        f.write(f"{c}\t{len(ns)}\t{nbytes(ns)}\n")
row("2b base descriptions and directions (currency, etc.)",
    {(b.get("properties") or {}).get(k) or "" for b in bases.values() for k in ("description", "directions")},
    "base_items.json properties")
gems = load(os.path.join(D, "gems.json"))
row("2c gem descriptions", {((g.get("active_skill") or {}).get("description") or "") for g in gems.values()} |
    {g.get("secondary_granted_effect", {}) and "" for g in gems.values()} - {""}, "poe1/data/gems.json")

# 3. uniques
un = load(os.path.join(D, "uniques.json"))
row("3  unique names", {u["name"] for u in un.values()}, "poe1/data/uniques.json")
pob = set()
for p in glob.glob(os.path.join(CL, "PathOfBuilding/src/Data/Uniques/*.lua")) + \
         glob.glob(os.path.join(CL, "PathOfBuilding/src/Data/Uniques/Special/*.lua")):
    txt = open(p, encoding="utf-8").read()
    for m in re.finditer(r"\[\[\s*\n([^\n]+)\n", txt):
        pob.add(m.group(1).strip())
row("3x   PathOfBuilding Data/Uniques first lines (cross-check, not added)", pob, "PathOfBuilding/src/Data/Uniques/*.lua", add=False)
fl = load(os.path.join(D, "flavour.json"))
row("3a flavour texts (unique and other)", set(fl.values()) if isinstance(fl, dict) else set(fl), "poe1/data/flavour.json")

# 4. affix names (magic names are prefix + base + suffix); rare word lists absent
mods = load(os.path.join(D, "mods.json"))
row("4  affix names, item-domain prefix/suffix (magic item names)",
    {m["name"] for m in mods.values() if m.get("generation_type") in ("prefix", "suffix") and m.get("domain") in ("item", "flask", "abyss_jewel", "misc", "crafted", "affliction_jewel", "unveiled", "sentinel", "memory_lines", "tincture", "charm")},
    "poe1/data/mods.json")

# 5. labels
props = set()
for line in open(os.path.join(ACQ, "crates/acquisition-search/reference/properties-v1.toml"), encoding="utf-8"):
    if re.match(r"^(property|also)\s*=", line):
        props.update(re.findall(r'"([^"]*)"', line))
row("5  property names in the property table", props, "acquisition-search/reference/properties-v1.toml")
row("5a gem tags", set(load(os.path.join(D, "gem_tags.json")).values()) if isinstance(load(os.path.join(D, "gem_tags.json")), dict) else set(load(os.path.join(D, "gem_tags.json"))), "poe1/data/gem_tags.json")
row("5b gem/skill display names", {g.get("display_name") or "" for g in gems.values()}, "poe1/data/gems.json")

# word-slot fillers for 1c (Allocates <passive>, Level of all <gem> Gems, cluster jewels)
row("5c passive skill names (Default tree)", {v.get("name") or "" for v in load(os.path.join(D, "passive_skill_trees/Default.json"))["passives"].values()}, "poe1/data/passive_skill_trees/Default.json")
cj = load(os.path.join(D, "cluster_jewels.json"))
row("5d cluster jewel small-passive names and texts", {x["name"] for c in cj.values() for x in c["passive_skills"]} |
    {t for c in cj.values() for x in c["passive_skills"] for t in x.get("stat_text", [])} |
    {x["name"] for x in load(os.path.join(D, "cluster_jewel_notables.json"))}, "poe1/data/cluster_jewels.json, cluster_jewel_notables.json")

# 6. closed sets
ic = load(os.path.join(D, "item_classes.json"))
row("6  item class names", {c["name"] for c in ic.values()}, "poe1/data/item_classes.json")

# 7. art
arts = {(b.get("visual_identity") or {}).get("dds_file") or "" for b in bases.values()} | \
       {(u.get("visual_identity") or {}).get("dds_file") or "" for u in un.values()}
row("7  distinct art paths (bases + uniques)", arts, "base_items.json, uniques.json visual_identity", add=False)

rows.append(("TOTAL closed vocabulary (rows not marked cross-check/split)", len(union), nbytes(union), ""))
for r in rows:
    print("\t".join(str(x) for x in r))
print("handlers\t" + ", ".join(f"{k}:{v}" for k, v in hd.most_common()))
