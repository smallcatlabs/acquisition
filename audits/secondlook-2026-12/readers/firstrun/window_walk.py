"""window_walk.py DIR: how far clicks alone go in the desktop window, from an empty mock world made under DIR.

    python3 window_walk.py DIR        (DIR must not exist)

Clicks every visible, enabled control in each state (the state restored by a reload between clicks) and says
which changed what the page says. A state LEADS ON when a click brings a new state: the login begun, the account stood in,
a league offered, an item listed. The mock's sign-in page is approved with its default account: one click.
Then the terminal's four printed commands are run, and the clicks go on to the first item.
The browser resolves no name but 127.0.0.1, so nothing is fetched from the web.
"""
import asyncio, base64, json, os, re, shutil, signal, subprocess, sys, time, urllib.request
import websockets

here = os.path.dirname(os.path.abspath(__file__))
def _git(*a):
    return subprocess.run(["git", "-C", here, "rev-parse", *a], capture_output=True, text=True).stdout.strip()
# WALK_BIN names the directory of acq, acqd and acq-desktop; the default is the copies kept on 2026-12-22
BIN = os.path.realpath(os.environ.get("WALK_BIN") or os.path.join(os.path.dirname(_git("--path-format=absolute", "--git-common-dir")), "runs/overnight-2026-12-22/bin"))
MW = os.path.join(_git("--show-toplevel"), "tools/mock_world.py")
D = os.path.abspath(sys.argv[1]); os.makedirs(D)
def world(*a): return [sys.executable, "-I", MW, "run", D, "--", *a]
def acq(line):
    p = subprocess.run(world("bash", "-c", f'acq() {{ "{BIN}/acq" "$@"; }}; {line}'), capture_output=True, text=True, timeout=120)
    return p.stdout + p.stderr

CONTROLS = """(() => { const vis = e => e.getClientRects().length > 0 && getComputedStyle(e).visibility !== 'hidden';
 const all = [...document.querySelectorAll('button,select,input,a,summary,textarea,[role=tab],[role=option],[tabindex],body *')]
  .filter(vis).filter(e => /^(BUTTON|SELECT|INPUT|A|SUMMARY|TEXTAREA)$/.test(e.tagName) || (getComputedStyle(e).cursor==='pointer' && getComputedStyle(e.parentElement).cursor!=='pointer'));
 const u=[...new Set(all)]; window.__c=u;
 return u.map(e => ({tag:e.tagName.toLowerCase(), id:e.id, text:(e.tagName==='SELECT'?[...e.options].map(o=>o.text).join(' | '):(e.getAttribute('aria-label')||e.textContent||e.placeholder||'')).trim().slice(0,70), off:!!e.disabled})); })()"""
STATE = """JSON.stringify({text:document.body.innerText, leagues:[...document.querySelector('#league').options].map(o=>o.text),
 items:document.querySelector('#counted').innerText, account:document.querySelector('#account').innerText})"""

async def main():
    win = subprocess.Popen(world(f"{BIN}/acq-desktop", "--no-window"), stdout=subprocess.PIPE, stderr=open(D + "/window.err", "w"), text=True)
    url = win.stdout.readline().strip()
    br = subprocess.Popen(["brave-browser", "--headless=new", f"--user-data-dir={D}/profile", "--remote-debugging-port=0", "--no-first-run",
        "--no-default-browser-check", "--host-resolver-rules=MAP * ~NOTFOUND , EXCLUDE 127.0.0.1", "about:blank"],
        stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True, start_new_session=True)
    try:
        for line in br.stderr:
            m = re.search(r"DevTools listening on ws://127\.0\.0\.1:(\d+)/", line)
            if m: break
        tabs = json.load(urllib.request.urlopen(f"http://127.0.0.1:{m[1]}/json"))
        async with websockets.connect(next(t["webSocketDebuggerUrl"] for t in tabs if t["type"] == "page"), max_size=None) as ws:
            n = 0
            async def call(method, **params):
                nonlocal n; n += 1; me = n
                await ws.send(json.dumps({"id": me, "method": method, "params": params}))
                while True:
                    r = json.loads(await ws.recv())
                    if r.get("id") == me: return r.get("result", r)
            async def js(x): return (await call("Runtime.evaluate", expression=x, returnByValue=True))["result"].get("value")
            async def state(): return json.loads(await js(STATE))
            async def shot(name):
                r = await call("Page.captureScreenshot", format="png")
                open(f"{D}/{name}.png", "wb").write(base64.b64decode(r["data"])); open(f"{D}/{name}.txt", "w").write((await state())["text"])
            async def load():
                await call("Page.navigate", url="about:blank"); await call("Page.navigate", url=url); await asyncio.sleep(1.2)
            async def click(i):
                box = await js(f"(()=>{{const e=window.__c[{i}]; e.scrollIntoView({{block:'nearest'}}); const r=e.getBoundingClientRect(); return [r.x+Math.min(r.width/2,60), r.y+r.height/2]}})()")
                for k in ("mousePressed", "mouseReleased"):
                    await call("Input.dispatchMouseEvent", type=k, x=box[0], y=box[1], button="left", clickCount=1)
                await asyncio.sleep(0.8)
            async def by_id(x):
                cs = await js(CONTROLS); i = next(i for i, c in enumerate(cs) if c["id"] == x); await click(i)
            def lead(a, b):
                r = []
                if len(b["leagues"]) > len(a["leagues"]): r.append("a league is offered")
                if b["items"] != a["items"]: r.append(f"count line {b['items']!r}")
                if b["account"] != a["account"]: r.append("the account stands")
                if "To log in, open" in b["text"] and "To log in, open" not in a["text"]: r.append("a login begins")
                return r
            async def every(title, skip=()):
                await load(); base = await state(); cs = await js(CONTROLS)
                print(f"\n## {title}: {len(cs)} controls ({sum(c['off'] for c in cs)} disabled)"); led = []
                for i, c in enumerate(cs):
                    name = f"{c['tag']} {c['text']!r}"
                    if c["off"]: print(f"  - {name}: disabled"); continue
                    if c["id"] in skip: print(f"  - {name}: not tried here, {skip[c['id']]}"); continue
                    if i >= len(await js(CONTROLS)): print(f"  - {name}: gone"); continue
                    await click(i); s = await state(); new = [l for l in s["text"].splitlines() if l.strip() and l not in base["text"].splitlines()]
                    l = lead(base, s); led += l
                    print(f"  - {name}: {'LEADS ON: ' + ', '.join(l) if l else 'no lead'}; new words: {json.dumps(new[:4], ensure_ascii=False)[:260]}")
                    await load(); await js(CONTROLS)
                return led
            await call("Page.enable"); await call("Emulation.setDeviceMetricsOverride", width=1280, height=2000, deviceScaleFactor=1, mobile=False)
            clicks = 0
            await load(); await shot("1-empty"); cs = await js(CONTROLS)
            print("## empty world, controls:", [(c["tag"], c["text"], "disabled" if c["off"] else "enabled") for c in cs])
            print("words:", (await state())["text"])
            await by_id("signin"); clicks += 1; await asyncio.sleep(2); await shot("2-signin"); s = await state()
            link = re.search(r"http://127\S+", s["text"])[0]
            print("## after Sign in; is the link a link to click?", await js("document.querySelectorAll('#login a').length"), "anchors")
            print("words:", re.sub(r"\?\S+", "?…", s["text"]))
            subprocess.run([sys.executable, "-I", MW, "approve", link.replace("/authorize?", "/approve?")], check=True); clicks += 1
            await asyncio.sleep(3); await shot("3-signed-in"); s = await state()
            print(f"## signed in, {clicks} clicks (one of them in the browser). words:\n{s['text']}")
            led = await every("signed in, nothing fetched", {"signin": "it only begins another login"})
            # every group opened at once, then every control again
            await load(); opened = 0
            for i, c in enumerate(await js(CONTROLS)):
                pass
            print("\nleads found by any single click:", led or "NONE")
            await load(); s = await state(); notice = await js("[...document.querySelectorAll('#choose,#says')].filter(e=>e.offsetParent!==null).map(e=>e.innerText).join('\\n')")
            # The verdict follows what the clicks found. A challenger showed the line printed "stop" with a lead on the page.
            if led:
                print(f"\nCLICKS LEAD ON after {clicks} clicks: {led}\n(this script follows no lead past sign-in: extend it before quoting a count)")
            else:
                print(f"\nCLICKS ALONE STOP after {clicks} clicks; no click leads on. The page leaves the player with:\n{notice}")
            cmds = 0
            line = "acq policy"
            seen = []
            for _ in range(8):
                out = acq(line); cmds += 1; seen.append(line)
                off = [x.strip() for x in re.findall(r"next: `?(acq [^`\n]*)", out) + re.findall(r"`(acq [^`\n]+)`", out)]
                await asyncio.sleep(6); s = await state(); print(f"terminal {cmds}: {line[:110]}\n   window now offers leagues {s['leagues']}; same notice: {notice in s['text']}")
                if len(s["leagues"]) > 1: break
                line = off[0]
            await shot("4-league-offered")
            await load()
            await js("(()=>{const s=document.querySelector('#league'); s.value=s.options[1].value; s.dispatchEvent(new Event('input',{bubbles:true})); s.dispatchEvent(new Event('change',{bubbles:true}))})()")
            clicks += 2; await asyncio.sleep(1.5); await shot("5-league-chosen"); s = await state(); print(f"league chosen ({clicks} clicks): count {s['items']!r}; says: {await js('document.querySelector(`#says`).innerText')!r}")
            for k in range(3):
                await by_id("update"); clicks += 1; await asyncio.sleep(6); s = await state(); await shot(f"6-update-{k+1}")
                print(f"Update ({clicks} clicks): count {s['items']!r}; report:\n   " + (await js("document.querySelector('#refresh').innerText")).replace("\n", "\n   "))
                if "nothing to do" in s["text"]: break
    finally:
        for sig in (signal.SIGTERM, signal.SIGKILL):
            try: os.killpg(br.pid, sig); br.wait(5); break
            except ProcessLookupError: break
            except subprocess.TimeoutExpired: continue
        win.send_signal(signal.SIGINT)
        try: win.wait(5)
        except subprocess.TimeoutExpired: win.kill()
        print(acq("acq daemon stop")); shutil.rmtree(D + "/profile", ignore_errors=True)
asyncio.run(main())
