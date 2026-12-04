#!/bin/bash
# Run on the Mac, in Terminal, by a person at the screen: the keychain
# answers nothing over ssh. It signs three test programs, makes one
# keychain item of no value, reads it from each, deletes it, and
# writes what happened to result.log beside this file.
set -u
cd "$(dirname "$0")"
ID='Developer ID Application: Small Cat Labs LLC (FPWFCYMZ2F)'
B=target/release
SVC=acquisition-spike-keychain
USR=probe
LOG=result.log
say() { echo "$*" | tee -a "$LOG"; }
: > "$LOG"

cp "$B/reader_b" "$B/reader_c"
sign() { codesign --force --options runtime --timestamp=none --identifier "$2" -s "$ID" "$B/$1" 2>&1 | tee -a "$LOG"; }
sign reader_a com.smallcatlabs.spike-keychain
sign reader_b com.smallcatlabs.spike-keychain
sign reader_c com.smallcatlabs.spike-other
for p in reader_a reader_b reader_c; do
  say "$p: $(codesign -d -r- "$B/$p" 2>&1 | grep designated) cdhash $(codesign -d -vvv "$B/$p" 2>&1 | grep '^CDHash=')"
done

say "--- 1. reader_a makes the item (no prompt expected)"
say "$("$B/reader_a" write $SVC $USR)"
say "--- 2. reader_a reads its own item (no prompt expected)"
say "$("$B/reader_a" read $SVC $USR)"
say "--- 3. THE QUESTION: reader_b, another program under the same identifier, reads it"
say "    If a keychain prompt appears, click Deny."
say "$("$B/reader_b" read $SVC $USR)"
say "--- 4. reader_b again, as the child of another program"
say "$(/usr/bin/python3 -c 'import subprocess,sys; sys.stdout.write(subprocess.run(sys.argv[1:],capture_output=True,text=True).stdout)' "$B/reader_b" read $SVC $USR)"
say "--- 5. THE CONTROL: reader_c, the same code under another identifier, reads it"
say "    A keychain prompt SHOULD appear now. Click Deny."
say "$("$B/reader_c" read $SVC $USR)"
say "--- 6. reader_a deletes the item"
say "$("$B/reader_a" delete $SVC $USR)"
say "done: $(date -u +%Y-%m-%dT%H:%M:%SZ) macOS $(sw_vers -productVersion)"
