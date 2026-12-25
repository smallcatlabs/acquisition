"""One compile side at a time, as the Windows gate runs it.
wc.py <rounds> <suite 0|1> <side>...   sides alternate, order rotated each round; round 0 is a
warm-up that also builds the side's third-party crates, in a target directory of its own where
its setting is in their fingerprint. suite 1 runs the whole test step after each later compile."""
import ctypes, glob, json, os, re, shutil, subprocess, sys, time
WS = [f"acquisition-{n}" for n in "protocol client daemon pacing transport store plan search verbs loopback window desktop cli mcp".split()]
LINK = "CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER"
BUILD = ["cargo", "build", "--workspace", "--locked", "--timings"]
TEST = ["cargo", "nextest", "run", "--workspace", "--all-targets", "--locked", "--profile", "ci", "--no-run", "--timings"]
D0 = {"CARGO_PROFILE_DEV_DEBUG": "0"}
STRIP = {"CARGO_PROFILE_DEV_STRIP": "debuginfo"}
SIDES = {
    "base": {}, "debug0": D0, "debug0strip": D0 | STRIP,
    "lines": {"CARGO_PROFILE_DEV_DEBUG": "line-tables-only"},
    "lld": {LINK: "rust-lld.exe"}, "lld-debug0": D0 | {LINK: "rust-lld.exe"},
    "lld-debug0strip": D0 | STRIP | {LINK: "rust-lld.exe"},
    "testfirst": {}, "testfirst-debug0": D0, "testfirst-lld": {LINK: "rust-lld.exe"},
    "testfirst-lld-debug0": D0 | {LINK: "rust-lld.exe"},
    "wrapped": {"RUSTC_WORKSPACE_WRAPPER": os.path.abspath("wc/wrap.exe"), "WC_WRAP_LOG": os.path.abspath("wc-out/wrap.tsv")},
}
CGU = "CARGO_PROFILE_DEV_CODEGEN_UNITS"
LTO = {"CARGO_PROFILE_DEV_LTO": "off"}
SIDES |= {"ltooff": LTO, "ltooff-debug0": LTO | D0, "cgu16": {CGU: "16"}, "cgu4": {CGU: "4"}, "cgu1": {CGU: "1"}, "opt0": {}}
FLAGS = {"opt0": [x for n in ("search", "store", "plan") for x in ("--config", f"profile.dev.package.acquisition-{n}.opt-level=0")]}
OWN = {"lld": "lld", "ltooff": "lto", "ltooff-debug0": "lto", "cgu16": "cgu16", "cgu4": "cgu4", "cgu1": "cgu1"}
os.makedirs("wc-out", exist_ok=True)

def cpu():
    i, k, u = (ctypes.c_uint64() for _ in range(3))
    ctypes.windll.kernel32.GetSystemTimes(ctypes.byref(i), ctypes.byref(k), ctypes.byref(u))
    return i.value / 1e7, (k.value + u.value) / 1e7  # kernel holds idle

def run(cmd, env, tag):
    T = env["CARGO_TARGET_DIR"]
    shutil.rmtree(f"{T}/cargo-timings", ignore_errors=True)
    i0, a0 = cpu(); t = time.perf_counter()
    p = subprocess.run(cmd, env=env, stderr=subprocess.PIPE, text=True, encoding="utf-8", errors="replace")
    wall = time.perf_counter() - t; i1, a1 = cpu()
    comp = re.findall(r"^\s*Compiling (\S+)", p.stderr, re.M)
    r = {"rc": p.returncode, "wall": round(wall, 1), "busy_cpu": round((a1 - a0) - (i1 - i0), 1), "idle_cpu": round(i1 - i0, 1),
         "ws": sum(c in WS for c in comp), "third": sum(c not in WS for c in comp)}
    html = glob.glob(f"{T}/cargo-timings/cargo-timing-*.html")
    if html:
        shutil.copy(html[0], f"wc-out/{tag}.html")
        m = re.search(r"const UNIT_DATA = (\[.*?\]);\s*\n", open(html[0], encoding="utf-8").read(), re.S)
        units = json.loads(m[1]) if m else []
        r["units"] = len(units); r["units_ws"] = sum(u["name"] in WS for u in units)
        json.dump(units, open(f"wc-out/{tag}.json", "w"))
    if p.returncode or not html: print(p.stderr[-6000:])
    return r

def side(name, rnd):
    T = os.path.abspath("target-" + OWN[name] if name in OWN else "target")
    env = os.environ | SIDES[name] | {"CARGO_TARGET_DIR": T}
    extra = FLAGS.get(name, [])
    c = subprocess.run(["cargo", "clean"] + [x for w in WS for x in ("-p", w)], env=env, capture_output=True, text=True)
    left = len(glob.glob(f"{T}/debug/deps/*acquisition*"))
    order = [("test", TEST), ("build", BUILD)] if name.startswith("testfirst") else [("build", BUILD), ("test", TEST)]
    row = {"side": name, "round": rnd, "clean_rc": c.returncode, "left": left}
    for k, cmd in order: row[k] = run(cmd + extra, env, f"{name}-{rnd}-{k}")
    row["total"] = round(sum(row[k]["wall"] for k, _ in order), 1)
    exe = glob.glob(f"{T}/debug/deps/*.exe"); pdb = glob.glob(f"{T}/debug/deps/*.pdb")
    row["exe"] = [len(exe), sum(map(os.path.getsize, exe)) >> 20]; row["pdb"] = [len(pdb), sum(map(os.path.getsize, pdb)) >> 20]
    if SUITE and rnd:
        tmp = os.environ["RUNNER_TEMP"]; t = time.perf_counter(); i0, a0 = cpu()
        p = subprocess.run([a for a in TEST if a not in ("--no-run", "--timings")] + extra, env=env | {"ACQ_KEYRING_ROUNDTRIP": "1", "TEMP": tmp, "TMP": tmp},
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding="utf-8", errors="replace")
        i1, a1 = cpu(); m = re.search(r"Summary.*", p.stdout)
        row["suite"] = {"rc": p.returncode, "wall": round(time.perf_counter() - t, 1), "busy_cpu": round((a1 - a0) - (i1 - i0), 1),
                        "compiled": len(re.findall(r"^\s*Compiling ", p.stdout, re.M)), "summary": m and m[0]}
        open(f"wc-out/{name}-{rnd}-suite.log", "w", encoding="utf-8").write(p.stdout)
        if p.returncode: print("\n".join(l for l in p.stdout.splitlines() if re.match(r"\s*(FAIL|TIMEOUT|ABORT|error)", l)))
    row["free_gb"] = shutil.disk_usage(".").free >> 30
    print("WCROW " + json.dumps(row), flush=True)
    open("wc-out/rows.jsonl", "a").write(json.dumps(row) + "\n")

rounds, SUITE, sides = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3:]
for rnd in range(rounds):
    k = rnd % len(sides)
    for s in sides[k:] + sides[:k]: side(s, rnd)
