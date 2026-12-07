"""Classify test lines of the given files at HEAD. A test line is per lines.py. Items (fns) among
test lines are classified: DELETED if the fn name names the socket door; REWRITTEN if its body
names the socket door (pattern SOCK) or, outside the daemon crate, the client/protocol request API
(pattern API); else UNCHANGED. Lines outside any fn count UNCHANGED. Prints per-file totals."""
import sys, re, subprocess, importlib.util
def load(name, p):
    spec = importlib.util.spec_from_file_location(name, p); m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m); return m
L = load("lines", sys.argv[1]); I = load("items", sys.argv[2])
NAME = re.compile(r'hello|frame|socket|pipe|listener|handle_conn|subscri|handshake|unresponsive|stalled|stop_any|oversize|bootstrap|c85_|c86_|c112_|watch_recovery', re.I)
SOCK = re.compile(r'\bhello\b|Bootstrap|FrameReader|Frame::|MAX_FRAME|(?<![A-Za-z"_.])socket(?![A-Za-z"_])|socket_path|named_pipe|NamedPipe|(?<!Tcp)Listener::bind|handle_conn|[Ss]ubscri|connections|handshake|Unresponsive|Stalled|stop_any|UnixStream|UnixListener|ACQ_HELLO_WITHIN|write_line')
API = re.compile(r'Client::|client\.request|\.request\(|Request::[A-Z]|Response::[A-Z]|Observed|ConnectError|DaemonId|connect_at|observe_at|expect_ack|DaemonError')
mode = sys.argv[3]
tot = {"deleted":0,"rewritten":0,"unchanged":0}
for path in sys.argv[4:]:
    cls = L.classes("HEAD", path)
    text = "\n".join(L.lines_of("HEAD", path))
    lines = text.split("\n")
    lab = ["unchanged" if c=="test" else None for c in cls]
    for s,e,d,k,nm in I.items(text):
        if k != "fn": continue
        if any(cls[i-1] != "test" for i in range(s, min(e, len(cls))+1)): continue
        body = "\n".join(l for l in lines[s-1:e] if not l.lstrip().startswith("//"))
        if NAME.search(nm) and SOCK.search(body): c = "deleted"
        elif SOCK.search(body) or (mode == "api" and API.search(body)): c = "rewritten"
        else: c = "unchanged"
        for i in range(s, min(e,len(lab))+1):
            if lab[i-1] is not None:
                # a deeper item overrides only toward unchanged? keep strongest
                order = {"deleted":3,"rewritten":2,"unchanged":1}
                if lab[i-1]=="unchanged" or order[c] > order[lab[i-1]]:
                    lab[i-1] = c
    ft = {"deleted":0,"rewritten":0,"unchanged":0}
    for x in lab:
        if x: ft[x]+=1; tot[x]+=1
    if ft["deleted"] or ft["rewritten"]:
        print(f'{ft["deleted"]}\t{ft["rewritten"]}\t{ft["unchanged"]}\t{path}')
print(f'TOTAL\t{tot["deleted"]}\t{tot["rewritten"]}\t{tot["unchanged"]}')
