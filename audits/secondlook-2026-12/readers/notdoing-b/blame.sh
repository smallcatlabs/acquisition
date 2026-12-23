#!/bin/bash
# last change of each Not doing line at HEAD
cd .
for f in frontends search trade pricing; do git blame -s --date=short decisions/$f.md >/dev/null; s=$(awk '/^## Not doing/{print FNR}' decisions/$f.md); e=$(awk '/^## Retired/{print FNR}' decisions/$f.md)
git blame --date=short -L $s,$e decisions/$f.md | grep -E '\) - ' | sed -E "s/^(.{9,12}) .*([0-9]{4}-[0-9]{2}-[0-9]{2}) +([0-9]+)\) (.{90}).*/$f:\3 \1 \2 \4/"; done
