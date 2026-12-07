import sys, re, importlib.util, subprocess
spec = importlib.util.spec_from_file_location("lines", sys.argv[1]); L = importlib.util.module_from_spec(spec); spec.loader.exec_module(L)
pats = {
 "spawn": r"tokio::spawn\(|\btask::spawn\(|\.spawn\(async|JoinSet|spawn_local",
 "spawn_blocking": r"spawn_blocking",
 "select": r"select!",
 "mpsc/oneshot": r"\bmpsc::|\boneshot::",
 "Notify": r"\bNotify\b",
 "watch": r"\bwatch::",
 "broadcast": r"\bbroadcast::",
 "timeout": r"\btimeout\(|timeout_at\(",
 "sleep": r"\bsleep\(|sleep_until\(",
 "signal": r"tokio::signal|signal::unix|signal::ctrl_c|\bSignalKind\b",
 "Semaphore": r"\bSemaphore\b",
 "async_mutex": r"tokio::sync::(Mutex|RwLock)",
 "net/io": r"tokio::net|tokio::io|AsyncRead|AsyncWrite|named_pipe|UnixListener|UnixStream",
 "async fn": r"\basync fn\b",
 ".await": r"\.await\b",
}
for p in L.files("HEAD", "crates/acquisition-daemon/src"):
    if not p.endswith(".rs"): continue
    cls = L.classes("HEAD", p); lines = L.lines_of("HEAD", p)
    for i,(c,t) in enumerate(zip(cls, lines), 1):
        if c != "production": continue
        s = t.strip()
        if s.startswith("//"): continue
        for k,r in pats.items():
            if re.search(r, t):
                print(f"{k}\t{p}:{i}\t{s[:110]}")
