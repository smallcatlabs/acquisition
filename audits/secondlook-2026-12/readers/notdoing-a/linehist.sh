#!/bin/sh
# git log -L history of one line: linehist.sh <area> <lineno>
git log -L$2,$2:decisions/$1.md --format='@@@ %h %cs %s' | grep -E '^@@@|^[+-][^+-]' 
