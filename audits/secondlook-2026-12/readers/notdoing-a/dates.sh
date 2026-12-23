#!/bin/bash
# per line: blame (last change), then every commit that added/removed its key phrase, oldest first
while IFS='|' read -r file key; do
 n=$(awk -v k="$key" '/^## Not doing/{f=1;next} /^## /{f=0} f&&index($0,k){print NR;exit}' decisions/$file.md)
 echo "## $file:$n $key"
 git blame -s --date=short -L$n,$n decisions/$file.md | cut -d' ' -f1 | tr -d '^' | while read h; do git log -1 --format='  last: %h %cs %s' $h; done
 git log --reverse --format='  -S: %h %cs %s' -S"$key" -- . | cut -c1-150 | head -8
done <<'K'
daemon|Packaging beyond the GitHub archives
daemon|A second installation targeting one world
daemon|keyring 4's per-platform stores
daemon|A GUI-hosted daemon
daemon|under a supervisor (launchd
daemon|musl static Linux
daemon|An allowlist of GGG's policy
daemon|Keeping GGG's text out of the send journal
daemon|Typing GGG's text
daemon|Replacing GGG's policy and rule names
daemon|A failed retention prune
daemon|Sending with no daemon
daemon|A smaller daemon by giving up
daemon|Frontends reaching the daemon through the store
network|A wire-send budget
network|A journal line written before a token POST
network|A second judge of every send
store|An injected clock in the store
store|A migration of a world file
store|Sweeping the kept bytes
store|Holding the facts door
store|Deleting a forgotten account
plans|Dynamic `--deep` fan-out
plans|Type-level sync-policy filters
plans|A daemon-side check against two applies
plans|`notes` on a selection plan
process|A gate check that counts the reviews
process|A test-line budget in the gate
process|A byte budget on
process|A ledger file of closed steps
process|A skill for driving workers
K
