#!/bin/bash
# show.sh from to : the sampled commits' subject, body (cut), and lines by class
while IFS=$'\t' read -r n w h fr; do [ "$n" = n ] && continue; [ $n -lt $1 -o $n -gt $2 ] && continue
echo "#$n $h $w $(git log -1 --format=%s $h | cut -c1-150)"
git log -1 --format=%b $h | grep -v -E '^(Co-Auth|Assisted|Claude-Session)' | tr '\n' ' ' | cut -c1-430; echo
awk -F'\t' -v h=$h 'index($1,h)==1{printf "  %s+%s-%s",$4,$5,$6}END{print ""}' churn.tsv
done < sample.tsv
