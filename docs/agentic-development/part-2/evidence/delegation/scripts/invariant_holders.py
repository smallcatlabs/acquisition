import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""3e: for each test or constant the five invariants name at the freeze, the commits in 10c40dc2..2db7dc95 that touched
its body (git log -L over the body's line range at the freeze, found by brace matching from the line that names it),
and the whole-file history of the two named checks' files. For each commit: date, subject, trailer model, and whether
the message quotes or names the owner's word (regex below; a reading aid, not a verdict).
Run: python3 -I scripts/invariant_holders.py > invariant_holders.txt"""
import subprocess, re
E = os.environ["ACQ_REPO"]
def git(*a): return subprocess.run(["git", "-C", E, *a], capture_output=True, text=True).stdout
ITEMS = [("crates/acquisition-daemon/src/ratelimit/tests/spec.rs", "fn c161_each_send_is_cut_at_its_deadline_and_releases_its_permit"),
 ("crates/acquisition-daemon/src/ratelimit/tests/spec.rs", "fn common_gate_caps_each_send_until_its_body_completes"),
 ("crates/acquisition-daemon/src/ratelimit/tests/spec.rs", "fn pacing_table"),
 ("crates/acquisition-daemon/src/ratelimit/tests/spec.rs", "fn eta_counts_reported_hits_the_local_history_never_saw"),
 ("crates/acquisition-daemon/src/ratelimit/tests/spec.rs", "fn eta_keeps_local_hits_a_lower_reported_count_leaves_out"),
 ("crates/acquisition-daemon/src/daemon/tests/harness.rs", "fn assert_never_over_the_limit"),
 ("crates/acquisition-daemon/src/daemon/tests/dispatch.rs", "a_cloudflare_block_admits_nothing_and_survives_a_restart: {case}"),
 ("crates/acquisition-daemon/src/daemon/tests/dispatch.rs", "dispatcher_never_retries_403_or_503: {case}"),
 ("crates/acquisition-daemon/src/mockggg.rs", "const REGISTERED_USER_AGENT"),
 ("crates/acquisition-transport/src/lib.rs", "fn the_production_transport_sends_the_prepared_user_agent_not_its_default"),
 ("crates/acquisition-client/tests/contract.rs", "fn the_built_daemon_carries_the_registrations_user_agent"),
 ("crates/acquisition-daemon/src/auth.rs", "fn a_secret_and_a_keyring_entry_have_no_serialize"),
 ("crates/acquisition-daemon/src/auth.rs", "fn a_secret_and_a_token_responses_debug_name_no_token"),
 ("crates/acquisition-daemon/src/daemon/tests/login.rs", "fn a_login_and_a_refresh_leave_no_token_in_any_file_of_the_world")]
OWN = re.compile(r"(owner|his word|the owner's word|ruled|\"[^\"]{3,80}\")", re.I)
def body_range(path, needle):
    lines = git("show", f"2db7dc95:{path}").splitlines()
    i = next(k for k, l in enumerate(lines) if needle in l)
    # walk back to the enclosing fn / scenario start for table entries
    if "{case}" in needle:
        j = i
        while j > 0 and "Scenario {" not in lines[j] and "fn " not in lines[j]: j -= 1
        i = j
    depth = 0; started = False
    for k in range(i, len(lines)):
        depth += lines[k].count("{") - lines[k].count("}")
        if "{" in lines[k]: started = True
        if started and depth <= 0: return i + 1, k + 1
        if not started and lines[k].rstrip().endswith(";"): return i + 1, k + 1
    return i + 1, len(lines)
def describe(h):
    msg = git("show", "-s", "--format=%B", h)
    tr = re.findall(r"Assisted-by: Claude (\S+ \S+)", msg)
    own = "owner-named" if re.search(r"owner", msg, re.I) else "-"
    return tr[0] if tr else "no-trailer", own
for path, needle in ITEMS:
    s, e = body_range(path, needle)
    out = git("log", "-L", f"{s},{e}:{path}", "--format=@@%h %ad %s", "--date=short", "--no-patch", "10c40dc2..2db7dc95")
    hs = [l[2:] for l in out.splitlines() if l.startswith("@@")]
    print(f"## {needle}  ({path}:{s}-{e}) commits in range: {len(hs)}")
    for h in hs:
        tr, own = describe(h.split()[0]); print(f"   {h[:150]}  [{tr}; {own}]")
for path in ["tools/arch-check.sh", ".cargo/mutants.toml"]:
    out = git("log", "--format=%h %ad %s", "--date=short", "10c40dc2..2db7dc95", "--", path).splitlines()
    print(f"## whole file {path}: commits in range: {len(out)}")
    for h in out:
        tr, own = describe(h.split()[0]); print(f"   {h[:150]}  [{tr}; {own}]")
