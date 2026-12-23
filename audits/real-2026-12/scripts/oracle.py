import json,sqlite3,os,re,collections as C
import glob
c=sqlite3.connect('file:'+[f for f in glob.glob(os.environ['ACQ_STORE_DIR']+'/ggg/*.db') if 'daemon' not in f and 'annotations' not in f][0]+'?mode=ro',uri=True)
B=[json.loads(j) for j, in c.execute("select json from items where realm='pc' and league='Standard' and removed_at is null")]
R={}
for n,w,cnt,says,told,q,ref in json.load(open("form-pc.json")): R[n if w not in("Yes",) and not n.endswith("option") else n+"/"+w]=int(cnt.split()[0])
def num(s): m=re.search(r"-?\d+(\.\d+)?",s.replace(",","")); return float(m.group()) if m else None
def P(b,name,arrs=("properties","additionalProperties")):
    for a in arrs:
        for p in b.get(a,[]) or []:
            if p["name"]==name and p["values"]: return num(p["values"][0][0])
def req(b,*ns):
    for p in b.get("requirements",[]) or []:
        if p["name"] in ns: return num(p["values"][0][0])
def ge(v,x): return v is not None and v>=x
def groups(b):
    g=C.defaultdict(list)
    for s in b.get("sockets",[]) or []: g[s["group"]].append(s.get("sColour"))
    return g
def lk(b,c,n): return any(sum(1 for x in g if x==c)>=n for g in groups(b).values())
def cnt(b,c): return sum(1 for s in b.get("sockets",[]) or [] if s.get("sColour")==c)
def mods(b,flag): return any(isinstance(m,dict) and m.get("flags",{}).get(flag) for k in b if k.endswith("Mods") and isinstance(b[k],list) for m in b[k])
O={
"type_filters.rarity.option/Normal":lambda b:b.get("rarity")=="Normal","type_filters.rarity.option/Magic":lambda b:b.get("rarity")=="Magic",
"type_filters.rarity.option/Rare":lambda b:b.get("rarity")=="Rare","type_filters.rarity.option/Unique":lambda b:b.get("rarity")=="Unique",
"weapon_filters.aps.min":lambda b:ge(P(b,"Attacks per Second"),1.5),
"weapon_filters.crit.min":lambda b:b["frameType"]!=4 and ge(P(b,"Critical Strike Chance"),7),
"armour_filters.block.min":lambda b:ge(P(b,"Chance to Block"),25),
"socket_filters.sockets.min":lambda b:len(b.get("sockets",[]))>=6,"socket_filters.links.min":lambda b:any(len(g)>=6 for g in groups(b).values()),
**{f"socket_filters.sockets.{k.lower()}":(lambda b,k=k:cnt(b,k)>=3) for k in"RGBWA"},**{f"socket_filters.links.{k.lower()}":(lambda b,k=k:lk(b,k,3)) for k in"RGBWA"},
"req_filters.lvl.min":lambda b:ge(req(b,"Level"),70),"req_filters.str.min":lambda b:ge(req(b,"Str","Strength"),150),"req_filters.dex.min":lambda b:ge(req(b,"Dex","Dexterity"),150),"req_filters.int.min":lambda b:ge(req(b,"Int","Intelligence"),150),
"map_filters.map_packsize.min":lambda b:ge(P(b,"Monster Pack Size"),20),"map_filters.map_iiq.min":lambda b:ge(P(b,"Item Quantity"),50),"map_filters.map_iir.min":lambda b:ge(P(b,"Item Rarity"),30),"map_filters.area_level.min":lambda b:ge(P(b,"Area Level"),80),"map_filters.map_bonus.min":lambda b:ge(P(b,"Atlas Drops"),1),
"misc_filters.quality.min":lambda b:any(ge(P(b,n),20) for n in {p["name"] for p in b.get("properties",[]) if p["name"].startswith("Quality")}),
"misc_filters.ilvl.min":lambda b:max(b["ilvl"],b.get("itemLevel",0))>=84,"misc_filters.gem_level.min":lambda b:b["frameType"]==4 and ge(P(b,"Level"),20),
"misc_filters.stack_size.min":lambda b:b.get("stackSize",0)>=100,"misc_filters.memory_level.min":lambda b:ge(P(b,"Memory Strands"),1),"misc_filters.stored_experience.min":lambda b:ge(P(b,"Stored Experience"),1),
"misc_filters.crafted.option/Yes":lambda b:mods(b,"crafted"),"misc_filters.crucible_item.option/Yes":lambda b:bool(b.get("crucibleMods")),"enchanted/Yes":lambda b:bool(b.get("enchantMods")),
"influenced/Yes":lambda b:bool(set(b.get("influences",{}))&{"shaper","elder","crusader","redeemer","hunter","warlord"}),
"misc_filters.identified.option/No":lambda b:not b["identified"],
"heist_filters.heist_wings.min":lambda b:ge(P(b,"Wings Revealed"),1),
"misc_filters.gem_level_progress.min":lambda b:b["frameType"]==4 and any(p["name"]=="Experience" and p.get("progress",0)>=.5 for p in b.get("additionalProperties",[])),
}
for f,k in {"fractured_item":"fractured","synthesised_item":"synthesised","searing_item":"searing","tangled_item":"tangled","corrupted":"corrupted","twice_corrupted":"doubleCorrupted","mirrored":"duplicated","split":"split","veiled":"veiled","vestigial":"vestigial","mutated":"mutated"}.items(): O[f"misc_filters.{f}.option/Yes"]=lambda b,k=k:b.get(k) is True
for h in("lockpicking","brute_force","perception","demolition","counter_thaumaturgy","trap_disarmament","agility","deception","engineering"):
    nm=h.replace("_"," ").title().replace("Counter Thaumaturgy","Counter-Thaumaturgy")
    O[f"heist_filters.heist_{h}.min"]=lambda b,nm=nm:any(nm in p["name"]+json.dumps(p["values"]) and ("Requires" in p["name"]) for a in("properties","requirements") for p in b.get(a,[]))
print(len(B)); ok=0
for k,f in O.items():
    n=sum(1 for b in B if f(b)); r=R.get(k)
    if n==r: ok+=1
    else: print("DIFF",k,"raw",n,"form",r)
print("agree",ok,"of",len(O))
