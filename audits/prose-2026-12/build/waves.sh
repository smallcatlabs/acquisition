#!/bin/bash
A=<scratch>/abl; cd $A
for wave in "w1 w2 w3" "w4 w5 w6" "w7 w8 w9"; do
  for w in $wave; do kit/launch.sh $A/$w & done; wait
  for w in $wave; do echo "$w done: $(tail -1 out/$w.err) $(python3 -I -c "import json;d=json.load(open('out/$w.json'));print(d.get('subtype'),'turns',d.get('num_turns'),'cost',round(d.get('total_cost_usd',0),2),'s',round(d.get('duration_ms',0)/1000),'denials',len(d.get('permission_denials',[])))" 2>&1)"; done
done
