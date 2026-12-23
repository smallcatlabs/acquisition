# set each form input alone; print count, says, told, query. usage: form.py LEAGUE url
import subprocess,sys,json
lg,url,out=sys.argv[1:4]
js=r"""(async()=>{
 const nap=(ms)=>new Promise(r=>setTimeout(r,ms));
 const settle=async()=>{await nap(5); while(!Asker.current()) await nap(3); await nap(5);};
 const pick=(id,v)=>{const s=document.getElementById(id);s.value=v;s.dispatchEvent(new Event('change',{bubbles:true}));};
 pick('league',%s); await settle();
 document.querySelectorAll("#form .heading").forEach(h=>{if(h.getAttribute("aria-expanded")!=="true")h.click()}); await settle();
 const T={'socket_filters.sockets.min':'6','socket_filters.links.min':'6','weapon_filters.aps.min':'1.5','weapon_filters.crit.min':'7','weapon_filters.dps.min':'400','weapon_filters.pdps.min':'300','weapon_filters.edps.min':'300','cdps.min':'50','armour_filters.ar.min':'1000','armour_filters.ev.min':'1000','armour_filters.es.min':'300','armour_filters.ward.min':'50','armour_filters.block.min':'25','armour_filters.base_defence_percentile.min':'90','req_filters.lvl.min':'70','req_filters.str.min':'150','req_filters.dex.min':'150','req_filters.int.min':'150','map_filters.map_tier.min':'14','map_filters.map_packsize.min':'20','map_filters.map_iiq.min':'50','map_filters.map_iir.min':'30','map_filters.map_bonus.min':'1','map_filters.area_level.min':'80','misc_filters.quality.min':'20','misc_filters.ilvl.min':'84','misc_filters.gem_level.min':'20','misc_filters.gem_level_progress.min':'50','misc_filters.memory_level.min':'1','misc_filters.stored_experience.min':'1','misc_filters.stack_size.min':'100','heist_filters.heist_max_wings.min':'4','heist_filters.heist_wings.min':'1'};
 const res=[]; const names=Array.from(document.querySelectorAll('[data-input]')).map(e=>e.dataset.input).filter(n=>n.includes('.')||['priced','influenced','enchanted'].includes(n)).filter(n=>!n.endsWith('.max'));
 for(const n of names){ const q=()=>document.querySelector(`[data-input="${n}"]`);
  const vals=q().options?Array.from(q().options).map(o=>o.value).filter(v=>v):[T[n]||(n.match(/sockets\.[rgbwa]$/)?'3':n.match(/links\.[rgbwa]$/)?'3':'1')];
  for(const v of vals){ const e=q(); const words=e.options?Array.from(e.options).find(o=>o.value===v).text:v; e.value=v; e.dispatchEvent(new Event(e.options?'change':'input',{bubbles:true})); await settle();
   res.push([n,words,document.getElementById('counted').textContent,document.getElementById('says').hidden?'':document.getElementById('says').innerText,e.closest('.line').querySelector('.told').textContent,document.getElementById('query').textContent,(document.querySelector('.refusal')||{hidden:true}).hidden?'':document.querySelector('.refusal').innerText]);
  } const e=q(); e.value=''; e.dispatchEvent(new Event(e.options?'change':'input',{bubbles:true})); await settle(); }
 return res;})()""" % json.dumps(lg)
r=subprocess.run([sys.executable,"-I","walk.py",url,"shots","prof","wait:1","eval:"+js],capture_output=True,text=True)
if r.returncode: print(r.stderr[-1500:]); sys.exit(1)
d=json.loads(r.stdout); json.dump(d,open(out,"w"),indent=0)
for x in d:
    print(" | ".join(str(y).replace("\n"," / ")[:150] for y in x))
