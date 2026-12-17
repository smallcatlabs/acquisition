import subprocess, sys, re, os, importlib.util
spec=importlib.util.spec_from_file_location('m','/dev/null')
src=open('/tmp/claude-0/s/785317677639/scratchpad/mut/mutate.py').read()
M_src=src[:src.index('which = ')]
ns={}; exec(M_src.replace("import subprocess, sys, re, time, os",""),ns)
M=ns['M']; K=ns['K']; pristine=ns['pristine']
def run(env_extra):
    env=dict(os.environ, SIM_COUNT='1', SIM_SEEDS=os.environ.get('SEEDS','10000'), **env_extra)
    r=subprocess.run(['nice','-n','19','cargo','test','-q','-j','2','--test','main','count_violations','--','--nocapture'],cwd=K,env=env,capture_output=True,text=True)
    out=r.stdout+r.stderr
    f=re.search(r'COUNT failures by kind \(first seed\): (.*)',out)
    u=re.search(r'429s with the server unchanged: (\d+)',out)
    v=re.search(r'vetoes: (.*?);',out)
    return f"{f.group(1) if f else 'NO OUTPUT '+out[-300:]} | 429-unchanged {u.group(1) if u else '?'} | {v.group(1) if v else ''}"
try:
  for name in (sys.argv[1:] or list(M)):
    s=pristine
    for a,b in M[name]: s=s.replace(a,b,1)
    open(K+'/src/limiter.rs','w').write(s)
    print('##',name,flush=True)
    for mixed in ([''] if os.environ.get('NOMIX') else ['','1']):
        for il in (['1'] if os.environ.get('ILONLY') else ['','1']):
            e={}
            if mixed: e['SIM_MIXED']='1'
            if il: e['SIM_INTERLOCK']='1'
            print(f"  mixed={mixed or 0} interlock={il or 0}: {run(e)}",flush=True)
finally:
    open(K+'/src/limiter.rs','w').write(pristine)
