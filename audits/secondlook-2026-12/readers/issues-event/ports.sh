# every decided Gate (Windows) run on main since the ports step landed: its printed span, events, and pass/fail
for i in $(awk -F'\t' '($3=="success"||$3=="failure")&&$4>="2026-12-15T21:13"{print $1}' win-main.tsv); do
  gh run view $i --log > g.log 2>&1
  echo "$i $(awk -F'\t' -v i=$i '$1==i{print $3,$4}' win-main.tsv) span=$(grep -cE 'Tcpip events .* from 20' g.log) ev=[$(grep -E 'Z +Id +: 4[0-9]{3}' g.log | grep -oE ': 4[0-9]{3}' | tr -d ': ' | tr '\n' ' ')] nobuf=$(grep -c 'ERR_NO_BUFFER_SPACE' g.log)"
done
