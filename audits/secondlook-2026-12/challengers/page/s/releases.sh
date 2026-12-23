#!/bin/bash
# usage, from the worktree: bash releases.sh [today]
T=${1:-$(date +%F)}; R=smallcatlabs/acquisition
gh release list; git tag -l 'v*'
P=$(gh release view v1.0.0-alpha.1 --json publishedAt --jq .publishedAt)
echo "published $P; days to $T: $(( ( $(date -ud "$T" +%s) - $(date -ud "${P%T*}" +%s) ) / 86400 ))"
echo "commits since the tag on origin/main: all $(git rev-list --count v1.0.0-alpha.1..origin/main), first-parent $(git rev-list --count --first-parent v1.0.0-alpha.1..origin/main), merges $(git rev-list --count --merges v1.0.0-alpha.1..origin/main)"
S=$(git rev-list --count --full-history v1.0.0-alpha.1..origin/main -- ':(glob)crates/*/src/**'); E=$(git log --format=%x01%h --name-only v1.0.0-alpha.1..origin/main | python3 -Ic "
import sys;R=[x.split() for x in sys.stdin.read().split('\x01')[1:]];import re
print('no path listed (merges, empty):',sum(len(r)==1 for r in R),'| touch crates/*/src:',sum(any(re.match('crates/[^/]+/src/',f) for f in r[1:]) for r in R),'| other paths only:',sum(len(r)>1 and not any(re.match('crates/[^/]+/src/',f) for f in r[1:]) for r in R))")
echo "by git's own path filter: $S touch crates/*/src; by listing: $E"
echo "issues and pull requests by author:"; gh api "repos/$R/issues?state=all&per_page=100" --paginate --jq '.[]|(if .pull_request then "PR " else "issue " end)+.user.login' | sort | uniq -c
echo "discussions by author:"; gh api graphql -f query='{repository(owner:"smallcatlabs",name:"acquisition"){discussions(first:100){nodes{author{login}}}}}' --jq '.data.repository.discussions.nodes[].author.login' | sort | uniq -c
echo "issue comments by author:"; gh api "repos/$R/issues/comments?per_page=100" --paginate --jq '.[].user.login' | sort | uniq -c
gh release view v1.0.0-alpha.1 --json assets --jq '.assets[]|"\(.downloadCount) \(.name)"' | awk '{n+=$1; if($2!="SHA256SUMS")a+=$1; print} END{print "downloads: all assets " n ", archives alone " a}'
