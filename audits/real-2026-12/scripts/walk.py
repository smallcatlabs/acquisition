"""Walk the desktop window in a headless browser: the study's eyes.

    python3 -I walk.py ADDRESS OUTDIR PROFILE-DIR STEP...

ADDRESS is the first line `acq-desktop --no-window` prints. Each STEP is
one of:

    wait:SECONDS            sleep
    until:JS                wait (30 s at most) until the expression is true
    shot:NAME               write OUTDIR/NAME.png and OUTDIR/NAME.txt (the visible text)
    click:SELECTOR          click the first element the CSS selector finds
    clicktext:TEXT          click the innermost element whose own text is TEXT
    type:SELECTOR::TEXT     focus the element and type TEXT as key presses
    select:SELECTOR::VALUE  choose an option of a <select> by its value or its text
    key:NAME                press a key (Enter, ArrowDown, Home, ...)
    eval:JS                 evaluate and print the value
    size:WIDTHxHEIGHT       set the viewport (1280x800 at the start)
    time:LABEL::JS          do JS, wait until the page has its answer and shows every row in
                            view, then two frames; prints [answered ms, drawn ms, count]

The browser reaches 127.0.0.1 alone: an item's art, which the card asks
of GGG's image host, is refused by the resolver rule, so no card here
shows art. It is the player study's `walk.py` with those two changes.

It grew from `runs/overnight-2026-12-22/shot.py` (one address, one
picture). It sends nothing but to the address it is given: the browser
runs on a profile of its own under PROFILE-DIR, removed at the end,
and in a process group of its own, ended whole.
"""
import asyncio, base64, json, os, re, shutil, signal, subprocess, sys, tempfile, urllib.request

import websockets


async def main(url, outdir, profiles, steps):
    os.makedirs(outdir, exist_ok=True)
    os.makedirs(profiles, exist_ok=True)
    prof = tempfile.mkdtemp(prefix="walk-", dir=profiles)
    p = subprocess.Popen(
        ["brave-browser", "--headless=new", f"--user-data-dir={prof}", "--remote-debugging-port=0",
         "--no-first-run", "--no-default-browser-check", "--window-size=1280,800",
         "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1", "about:blank"],
        stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True,
        start_new_session=True)
    try:
        port = None
        for line in p.stderr:
            m = re.search(r"DevTools listening on ws://127\.0\.0\.1:(\d+)/", line)
            if m:
                port = m.group(1)
                break
        tabs = json.load(urllib.request.urlopen(f"http://127.0.0.1:{port}/json"))
        ws_url = next(t["webSocketDebuggerUrl"] for t in tabs if t["type"] == "page")
        async with websockets.connect(ws_url, max_size=None) as ws:
            n = 0

            async def call(method, **params):
                nonlocal n
                n += 1
                me = n
                await ws.send(json.dumps({"id": me, "method": method, "params": params}))
                while True:
                    r = json.loads(await ws.recv())
                    if r.get("id") == me:
                        return r.get("result", r)

            async def js(expression):
                r = await call("Runtime.evaluate", expression=expression, returnByValue=True, awaitPromise=True)
                if "exceptionDetails" in r:
                    raise SystemExit(f"script failed: {expression}\n{json.dumps(r['exceptionDetails'])[:600]}")
                return r["result"].get("value")

            async def centre(expression, what):
                box = await js(
                    f"(() => {{ const e = {expression}; if (!e) return null; e.scrollIntoView({{block:'nearest'}});"
                    " const r = e.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()")
                if not box:
                    raise SystemExit(f"nothing found to click: {what}")
                return box

            async def click_at(x, y):
                for kind in ("mousePressed", "mouseReleased"):
                    await call("Input.dispatchMouseEvent", type=kind, x=x, y=y, button="left", clickCount=1)

            await call("Emulation.setDeviceMetricsOverride", width=1280, height=800, deviceScaleFactor=1, mobile=False)
            await call("Page.navigate", url=url)
            await asyncio.sleep(1.5)
            for step in steps:
                verb, _, rest = step.partition(":")
                if verb == "wait":
                    await asyncio.sleep(float(rest))
                elif verb == "until":
                    for _ in range(300):
                        if await js(f"!!({rest})"):
                            break
                        await asyncio.sleep(0.1)
                    else:
                        print(f"until: never true: {rest}", file=sys.stderr)
                elif verb == "shot":
                    r = await call("Page.captureScreenshot", format="png")
                    with open(os.path.join(outdir, rest + ".png"), "wb") as f:
                        f.write(base64.b64decode(r["data"]))
                    with open(os.path.join(outdir, rest + ".txt"), "w") as f:
                        f.write(await js("document.body.innerText") or "")
                elif verb == "click":
                    await click_at(*await centre(f"document.querySelector({json.dumps(rest)})", rest))
                elif verb == "clicktext":
                    found = (
                        "Array.from(document.querySelectorAll('body *')).filter((e) => e.offsetParent !== null &&"
                        f" e.textContent.trim() === {json.dumps(rest)}).pop()")
                    await click_at(*await centre(found, rest))
                elif verb == "type":
                    selector, _, text = rest.partition("::")
                    await js(f"document.querySelector({json.dumps(selector)}).focus()")
                    await call("Input.insertText", text=text)
                elif verb == "select":
                    selector, _, value = rest.partition("::")
                    await js(
                        f"(() => {{ const s = document.querySelector({json.dumps(selector)});"
                        f" const o = Array.from(s.options).find((o) => o.value === {json.dumps(value)} || o.text === {json.dumps(value)});"
                        " if (!o) throw new Error('no such option: ' + Array.from(s.options).map((o) => o.text).join(' | '));"
                        " s.value = o.value; s.dispatchEvent(new Event('input', {bubbles: true}));"
                        " s.dispatchEvent(new Event('change', {bubbles: true})); })()")
                elif verb == "key":
                    for kind in ("keyDown", "keyUp"):
                        await call("Input.dispatchKeyEvent", type=kind, key=rest, code=rest)
                elif verb == "eval":
                    print(json.dumps(await js(rest), indent=1))
                elif verb == "time":
                    label, _, act = rest.partition("::")
                    v = await js("""(async () => { const t0 = performance.now(); %s;
                      const frame = () => new Promise((r) => requestAnimationFrame(r));
                      const nap = () => new Promise((r) => setTimeout(r, 1));
                      while (!Asker.current() || !Drawer.shows()) { await nap(); if (performance.now() - t0 > 60000) break; }
                      const t1 = performance.now(); await frame(); await frame();
                      return [Math.round(t1 - t0), Math.round(performance.now() - t0), document.getElementById('counted').textContent]; })()""" % act)
                    print("time", label, v)
                elif verb == "size":
                    w, _, h = rest.partition("x")
                    await call("Emulation.setDeviceMetricsOverride", width=int(w), height=int(h), deviceScaleFactor=1, mobile=False)
                else:
                    raise SystemExit(f"no such step: {step}")
    finally:
        # `brave-browser` is a wrapper: the browser is its child, so the
        # whole group is ended, never the wrapper alone
        for sig in (signal.SIGTERM, signal.SIGKILL):
            try:
                os.killpg(p.pid, sig)
                p.wait(5)
                break
            except ProcessLookupError:
                break
            except subprocess.TimeoutExpired:
                continue
        shutil.rmtree(prof, ignore_errors=True)


asyncio.run(main(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:]))
