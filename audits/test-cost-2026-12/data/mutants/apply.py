import sys
src=open('/tmp/claude-0/s/785317677639/scratchpad/mut/mutate.py').read()
ns={}; exec(src[:src.index('which = ')].replace("import subprocess, sys, re, time, os",""),ns)
s=ns['pristine']
if sys.argv[1]!='none':
    name=[k for k in ns['M'] if k.startswith(sys.argv[1]+' ')][0]
    for a,b in ns['M'][name]: s=s.replace(a,b,1)
open(ns['K']+'/src/limiter.rs','w').write(s)
