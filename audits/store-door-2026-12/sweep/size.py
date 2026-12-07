# Production lines by class, per crate, from hand-classified ranges (file:start-end) at HEAD 0e01e843.
# Totals per crate are lines.py's production counts. "rewritten" counts whole items, an upper bound.
prod_total = {"daemon":17657,"client":3293,"protocol":1667,"verbs":8695,"cli":23040,"mcp":2814,"desktop":754}
deleted = {
 "daemon": [("daemon/endpoint.rs",1,184),("frame.rs prod",1,106),("server.rs handle_conn",114,274),
            ("server.rs Signal/recv_event/write_line",1203,1269),("start.rs serve+AcceptErrors",659,729),
            ("daemon.rs Connections",950,1031)],
 "client": [("frame.rs prod",1,106),("endpoint.rs",1,136),("client.rs hello_within/parse_within",331,374),
            ("client.rs Unresponsive/Stalled/asked",376,502),("client.rs Signal/Subscription",1074,1145),
            ("client.rs handshake",1836,1910),("client.rs subscribe/exchange",1914,1933),("client.rs fn exchange",2024,2045)],
 "protocol": [("Bootstrap+BootstrapReply+readers",86,223),("Subscribe/Subscribed/Event/Resync variants",0,19)],
}
rewritten = {
 "daemon": [("server.rs handle_request",276,539),("server.rs is_idle/judge",677,720),("start.rs run_with_log",413,586),
            ("queue.rs stored_result..job_page_within",735,1038),("quote.rs quote",9,211),("login.rs auth_start",18,107),
            ("daemon.rs snapshot/list/waiting_etas",868,947)],
 "client": [("client.rs door, ids, verdicts, driver, request API (rest)",260,2104),("door.rs prod",1,483)],
 "protocol": [("Request",512,617),("Response",647,805)],
}
def n(rs): return sum(e-s+1 for _,s,e in rs)
fix = {"client": -(n(deleted["client"][2:]))}  # client.rs deleted ranges sit inside the rewritten span 260-2104
print("crate\tprod\tdeleted\trewritten(upper)\tunchanged")
T=[0,0,0,0]
for c,t in prod_total.items():
    d = n(deleted.get(c,[])); r = n(rewritten.get(c,[])) + fix.get(c,0)
    if c=="client":
        # remove deleted client.rs ranges that fall inside 260-2104 from rewritten
        pass
    print(f"{c}\t{t}\t{d}\t{r}\t{t-d-r}"); T=[T[0]+t,T[1]+d,T[2]+r,T[3]+t-d-r]
print("all\t%d\t%d\t%d\t%d"%tuple(T)); print("three(daemon,client,protocol)\t%d\t%d"%(17657+3293+1667, sum(n(deleted[c]) for c in deleted)))
