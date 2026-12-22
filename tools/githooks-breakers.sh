#!/usr/bin/env bash
# githooks-breakers.sh — proves the hooks under `.githooks/` hold C184
# (the commit trailer) and C186 (the committer on `main`), each case in a
# fresh scratch repository whose `core.hooksPath` is this tree's
# `.githooks`; a push case pushes to a bare scratch remote. CI's
# committer check (`tools/committer-check.sh`, which reads the hook's own
# test of a committer, `.githooks/claude-committers`) is read the same
# way, and its workflow is read for the step that runs it. In an agent's shell
# (`CLAUDECODE` set, at any value) a commit, a merge or a revert whose
# message names no assistant is refused, the refusal prints the line to
# add, and nothing is committed; Claude's `Co-Authored-By:` line is
# written as `Assisted-by:`. In a person's shell (`CLAUDECODE` unset) the
# hooks only rewrite that line, and a commit naming no assistant lands.
# In either shell a step's close that names no saved review, and gives no
# reason for having none, is refused; one made by `git commit-tree`, which
# runs no hook, is refused at its push to `main`.
#
# git runs `commit-msg` for a commit and a merge but never for a revert
# or a cherry-pick, which `prepare-commit-msg` holds, so the revert's
# cases are what prove that hook. A refusal is evidence only when it
# names the property, so each refused case requires the printed line and
# an unmoved `HEAD`. The user's own git configuration is not read
# (`GIT_CONFIG_GLOBAL`), so a signing key or a global hooks path changes
# nothing here. Run it when a hook changes; CI runs it beside the gate.
set -uo pipefail
self=$(cd "$(dirname "$0")" && pwd)/$(basename "$0")
hooks=$(cd "$(dirname "$0")/../.githooks" && pwd) || exit 2
TMPDIR=$(cd "${TMPDIR:-/tmp}" && pwd) || exit 2
export TMPDIR   # absolute, for the hooks' own temporary files too
scratch=$(mktemp -d "$TMPDIR/acq-githooks-breakers.XXXXXX") || exit 2
trap 'rm -rf "$scratch"' EXIT
# No case's git reads or writes this tree: the script leaves it here, and
# the variables that would point git back at it are unset.
unset $(git rev-parse --local-env-vars)
cd "$scratch" || exit 2
export GIT_CONFIG_GLOBAL=$scratch/gitconfig GIT_CONFIG_NOSYSTEM=1
: >"$GIT_CONFIG_GLOBAL"
unset CLAUDECODE GIT_EDITOR   # each case sets what it needs

LINE='Co-Authored-By: Claude <model> <noreply@anthropic.com>'   # what a refusal prints
CLAUDE='Co-Authored-By: Claude Breaker 1.0 <noreply@anthropic.com>'
WRITTEN='Assisted-by: Claude Breaker 1.0 <noreply@anthropic.com>'
HUMAN='Co-Authored-By: A Person <person@example.com>'

# A repository with a base commit on main and one on `side`, made in a
# person's shell; the case runs in it.
n=0
fresh() {
  n=$((n+1)); export repo=$scratch/r$n
  git init -q -b main "$repo" && cd "$repo" &&
    git config user.name breaker && git config user.email breaker@example.com &&
    git config core.hooksPath "$hooks" &&
    echo base >f && git add f && git commit -qm base &&
    git checkout -qb side && echo side >g && git add g && git commit -qm side &&
    git checkout -q main && echo main >>f && git commit -qam main
}

# ---- the harness -----------------------------------------------------------
pass=0; failed=0
# start <name> [<command that finishes the fixture>]: every case function's
# first line, with `|| return`. It leaves the shell in a fresh repository
# ($repo), or counts the case failed and nothing else of it runs.
start() {
  { fresh && bash -c "${2:-true}"; } >"$scratch/setup.err" 2>&1 && return
  printf 'FAIL    %-52s its scratch repository was not made: %s\n' "$1" "$(head -c 200 "$scratch/setup.err")"
  failed=$((failed+1)); return 1
}
# A PATH ($SHIM) whose utilities count their calls in $CALLS and fail the
# one numbered $FAIL_AT, saying nothing on stdout. A call takes the first
# free number up to 200, and exits 3 where it can take none.
export SHIM=$scratch/shim
mkdir "$SHIM"
for u in git grep sed awk cat mktemp mv dirname env; do
  printf '#!/bin/bash\ni=1; until "%s" "$CALLS/$i" 2>/dev/null; do [[ -d $CALLS/$i ]] && ((i < 200)) || exit 3; i=$((i+1)); done\n((i != FAIL_AT)) || { echo "%s $*" >"$CALLS.failed"; exit 2; }\nexec "%s" "$@"\n' \
    "$(command -v mkdir)" "$u" "$(command -v "$u")" >"$SHIM/$u"
done
chmod +x "$SHIM"/*
clip() { python3 -Ic 'import sys; print(sys.stdin.readline().rstrip("\n")[:90])'; }
# run_case <name> <refused|landed> <who: agent, agent-empty, person> <shell command> [<line the message must hold>...]
# A commit's command makes its own change first: the fixture leaves none.
run_case() {
  local name=$1 want=$2 who=$3 cmd=$4; shift 4
  local out status before after msg wrong=''
  start "$name" || return
  before=$(git rev-parse HEAD)
  case $who in
    agent)       out=$(CLAUDECODE=1 bash -c "$cmd" 2>&1); status=$? ;;
    agent-empty) out=$(CLAUDECODE= bash -c "$cmd" 2>&1); status=$? ;;
    person)      out=$(bash -c "$cmd" 2>&1); status=$? ;;
  esac
  after=$(git rev-parse HEAD); msg=$(git log -1 --format=%B)
  if [[ $want == refused ]]; then
    ((status != 0)) || wrong+=' it exited 0;'
    [[ $after == "$before" ]] || wrong+=' HEAD moved;'
    [[ $out == *"$LINE"* ]] || wrong+=' the refusal did not print the line;'
  else
    ((status == 0)) || wrong+=" it exited $status;"
    [[ $after != "$before" ]] || wrong+=' HEAD did not move;'
    for l in "$@"; do grep -qxF -- "$l" <<<"$msg" || wrong+=" the message lacks '$l';"; done
    ! grep -q '^Co-Authored-By: Claude' <<<"$msg" || wrong+=" Claude's Co-Authored-By line is left;"
  fi
  if [[ -z $wrong ]]; then
    printf 'ok      %-52s %s: %s\n' "$name" "$want" "$( ([[ $want == refused ]] && printf '%s\n' "$out" || printf '%s\n' "$msg") | clip)"; pass=$((pass+1))
  else
    printf 'FAIL    %-52s wanted %s, but%s exit %d, got:\n%s\n' "$name" "$want" "$wrong" "$status" "$(sed 's/^/          /' <<<"$out")"
    failed=$((failed+1))
  fi
}
nl=$'\n'

# With --one, a single case: what the last section runs from elsewhere.
if [[ ${1-} == --one ]]; then
  run_case 'a push the hook reads' landed person 'git init -q --bare "$repo.git" && git push -q "$repo.git" main && echo x >>f && git commit -qam "a change" && git push -q "$repo.git" main'
  ((failed == 0)); exit
fi

echo '== an agent'"'"'s shell: a commit naming no assistant is refused (C184)'
run_case 'a commit -m'                                    refused agent       'echo x >>f && git commit -qam "a change"'
run_case 'a commit written in an editor'                  refused agent       'echo x >>f && GIT_EDITOR="f() { printf \"by an editor\n\" >\"\$1\"; }; f" git commit -qa'
run_case 'a commit with --no-verify'                      refused agent       'echo x >>f && git commit -q --no-verify -am "a change"'
run_case 'CLAUDECODE set empty'                           refused agent-empty 'echo x >>f && git commit -qam "a change"'
run_case 'a merge'                                        refused agent       'git merge -q --no-ff -m "merge side" side'
run_case 'a revert'                                       refused agent       'git revert --no-edit HEAD'
run_case 'a cherry-pick'                                  refused agent       'git cherry-pick side'

echo '== an agent'"'"'s shell: the line is written as Assisted-by:'
run_case 'a commit -m with the line'                      landed  agent       "echo x >>f && git commit -qam 'a change${nl}${nl}${CLAUDE}'" "$WRITTEN"
run_case 'a merge with the line'                          landed  agent       "git merge -q --no-ff -m 'merge side${nl}${nl}${CLAUDE}' side" "$WRITTEN"
run_case 'a revert by --no-commit, then the line'         landed  agent       "git revert --no-commit HEAD && git commit -qm 'Revert main${nl}${nl}${CLAUDE}'" "$WRITTEN"

echo '== a person'"'"'s shell: the hooks only rewrite'
run_case 'a commit naming no assistant'                   landed  person      'echo x >>f && git commit -qam "a change"' 'a change'
run_case 'a human co-author kept, Claude'"'"'s line rewritten'  landed  person      "echo x >>f && git commit -qam 'a change${nl}${nl}${HUMAN}${nl}${CLAUDE}'" "$HUMAN" "$WRITTEN"
run_case 'a revert naming no assistant'                   landed  person      'git revert --no-edit HEAD'

# ---- a step's close names its reviews (the commit-msg hook) ---------------
# Each case runs after a history of its own: $saved saved a review under a
# name that is not the step's, $other saved none, and $aside saved one on
# the branch `side`, which main does not reach. A change is left staged.
SAVE='mkdir -p roadmap/reviews && echo a review >roadmap/reviews/other-name.md && git add roadmap && git commit -qm "a review"'
HIST="$SAVE && saved=\$(git rev-parse HEAD) && echo o >>f && git commit -qam other && other=\$(git rev-parse HEAD) && git checkout -q side && ${SAVE/a review >/aside >} && aside=\$(git rev-parse HEAD) && git checkout -q main && echo x >>f && git add f"
# close_case <name> <refused|landed> <the message after the subject> [<what a refusal says>] [<command in place of the commit>]
# In a person's shell. A refusal prints what is wrong and both lines to
# add, and HEAD stays where the history left it.
close_case() {
  local name=$1 want=$2 body=$3 says=${4-} cmd=${5:-'git commit -qm "$m"'}
  local out status wrong=''
  start "$name" || return
  out=$(bash -c "$HIST || exit 9; m=\"close: a step${nl}${nl}$body\"; b=\$(git rev-parse HEAD); $cmd; s=\$?; [[ \$(git rev-parse HEAD) == \$b ]] && echo UNMOVED; exit \$s" 2>&1); status=$?
  if [[ $want == refused ]]; then
    ((status != 0 && status != 9)) || wrong+=" it exited $status;"
    [[ $out == *UNMOVED* ]] || wrong+=' HEAD moved;'
    for l in "$says" 'Review: <sha>' 'No review: <why>'; do [[ $out == *"$l"* ]] || wrong+=" the refusal did not print '$l';"; done
  else
    ((status == 0)) || wrong+=" it exited $status;"
    [[ $out != *UNMOVED* ]] || wrong+=' HEAD did not move;'
  fi
  if [[ -z $wrong ]]; then
    printf 'ok      %-52s %s: %s\n' "$name" "$want" "$( ([[ $want == refused ]] && grep -m1 -F -- "$says" <<<"$out" || git log -1 --format=%s) | clip)"; pass=$((pass+1))
  else
    printf 'FAIL    %-52s wanted %s, but%s got:\n%s\n' "$name" "$want" "$wrong" "$(sed 's/^/          /' <<<"$out")"; failed=$((failed+1))
  fi
}
STEP="${nl}${nl}Step: a-step"

echo '== a step'"'"'s close names its saved reviews, or why it has none'
close_case 'a review saved earlier'                       landed  "Review: \$saved$STEP"
close_case 'a review since deleted from the tree'         landed  "Review: \$saved$STEP" '' 'git rm -q roadmap/reviews/other-name.md && [[ ! -e roadmap/reviews ]] && git commit -qm "$m"'
close_case 'a reason for no review'                       landed  "No review: documents alone.$STEP"
close_case 'no Step: line, a review of nothing named'     landed  'Review: nothing'
close_case 'an amend that keeps its review'               landed  "Review: \$saved$STEP" '' 'git commit -qm "$m" && git commit -q --amend --no-edit --date=now'
close_case 'neither'                                      refused "Reviewed cold.$STEP" 'It has no Review: line'
close_case 'No review: with no reason'                    refused "No review:$STEP" 'It has no Review: line'
close_case 'a sha that is no commit'                      refused "Review: 1234567$STEP" 'Review: 1234567 names no commit'
close_case 'a name that moves, not a sha'                 refused "Review: HEAD~1$STEP" 'Review: HEAD~1 names no commit'
close_case 'a branch whose name is hex, not a commit id'  refused "Review: deadbeef$STEP" 'names no commit' 'git branch deadbeef "$saved" && git commit -qm "$m"'
close_case 'an abbreviated commit id'                     landed  "Review: \${saved:0:9}$STEP"
close_case 'a review HEAD does not reach'                 refused "Review: \$aside$STEP" 'is not an earlier commit of this history'
close_case 'a commit that saved no review'                refused "Review: \$other$STEP" 'added no file under roadmap/reviews/'
close_case 'one good review and one bad'                  refused "Review: \$saved${nl}Review: \$other$STEP" 'added no file under roadmap/reviews/'
close_case 'one good review and an empty line after it'   refused "Review: \$saved${nl}Review:$STEP" 'names no commit'
close_case 'one good review and an empty line before it'  refused "Review:${nl}Review: \$saved$STEP" 'names no commit'
close_case 'an amend into a close that names none'        refused "$STEP" 'It has no Review: line' 'git commit -q --amend -m "$m"'
close_case 'a cherry-pick of a close whose review moved'  refused "Review: \$aside$STEP" 'is not an earlier commit of this history' 'c=$(git commit-tree -p HEAD -m "$m" "$(git write-tree)") && git reset -q --hard && git cherry-pick "$c"'
close_case 'a rebase of a close whose review moved'       refused "Review: \$aside$STEP" 'is not an earlier commit of this history' 'git reset -q --hard && git checkout -q side && echo c >h && git add h && git commit -qm "$m" && git rebase -q --onto "$other~2" side~2 side; s=$?; [[ $(git log -1 --format=%s) == "a review" ]] && b=$(git rev-parse HEAD); (exit $s)'

# ---- the pre-push hook (C186, the committer on main) ---------------------
# Each case pushes from a fresh repository to a bare remote that already
# holds its main (pushed through the hook by a person's commits). A
# refusal is evidence only when it names the property and the remote's
# ref is unmoved; a push that lands leaves the remote's ref at the local
# commit. A cloud session's commit is made with Claude as committer, as
# the cloud environment makes it.
REFUSAL='pre-push: main takes no commit whose committer is Claude'
CLOUD='GIT_COMMITTER_NAME=Claude GIT_COMMITTER_EMAIL=noreply@anthropic.com'
# push_case <name> <refused|landed> <remote ref to read> <shell command> [<setup run before the ref is read>] [<the way on a refusal prints>]
push_case() {
  local name=$1 want=$2 ref=$3 cmd=$4 pre=${5:-true} way=${6:-git rebase --force-rebase}
  local out status before after local_tip wrong=''
  start "$name" 'git init -q --bare "$repo.git" && git remote add origin "$repo.git" && git push -q origin main && '"$pre" || return
  before=$(git --git-dir="$repo.git" rev-parse -q --verify "$ref")
  out=$(bash -c "$cmd" 2>&1); status=$?
  after=$(git --git-dir="$repo.git" rev-parse -q --verify "$ref")
  local_tip=$(git rev-parse HEAD)
  if [[ $want == refused ]]; then
    ((status != 0)) || wrong+=' it exited 0;'
    [[ $after == "$before" ]] || wrong+=" the remote's $ref moved;"
    [[ $out == *"$REFUSAL"* ]] || wrong+=' the refusal did not name the rule;'
    [[ $out == *"$way"* ]] || wrong+=" the refusal did not print the way on ($way);"
    [[ $way == *--unshallow* || $out != *--unshallow* ]] || wrong+=' it offered --unshallow;'
    [[ $out != *--amend* ]] || wrong+=' it offered an amend, which edits whatever is checked out;'
    [[ $way == 'git rebase --force-rebase' || $out != *'git rebase'* ]] || wrong+=' it offered a rebase;'
  else
    ((status == 0)) || wrong+=" it exited $status;"
    [[ $after == "$local_tip" ]] || wrong+=" the remote's $ref is not the local commit;"
    [[ $after != "$before" ]] || wrong+=" the remote's $ref did not move;"
  fi
  if [[ -z $wrong ]]; then
    printf 'ok      %-52s %s: %s\n' "$name" "$want" "$( ([[ $want == refused ]] && grep -m1 -F "$REFUSAL" <<<"$out" || git log -1 --format='%cn: %s') | clip)"; pass=$((pass+1))
  else
    printf 'FAIL    %-52s wanted %s, but%s exit %d, got:\n%s\n' "$name" "$want" "$wrong" "$status" "$(sed 's/^/          /' <<<"$out")"
    failed=$((failed+1))
  fi
}

echo '== a push to main: a commit whose committer is Claude is refused (C186)'
push_case 'a cloud commit pushed to main'                 refused refs/heads/main "echo x >>f && $CLOUD git commit -qam 'a cloud change' && git push -q origin main"
push_case 'the committer named by its address alone'      refused refs/heads/main "echo x >>f && GIT_COMMITTER_NAME=Cloud GIT_COMMITTER_EMAIL=noreply@anthropic.com git commit -qam 'a cloud change' && git push -q origin main"
push_case 'a cloud commit under a person'"'"'s'                refused refs/heads/main "echo x >>f && $CLOUD git commit -qam 'a cloud change' && echo y >>f && git commit -qam 'a person' && git push -q origin main"
push_case 'a cloud branch pushed onto main'               refused refs/heads/main "git checkout -qb cloud && echo x >>f && $CLOUD git commit -qam 'a cloud change' && git push -q origin cloud:main"
push_case 'a cloud commit to a remote with no main'       refused refs/heads/main "echo x >>f && $CLOUD git commit -qam 'a cloud change' && git push -q origin main" 'git push -q origin :main'
push_case 'a cloud branch on the remote, then onto no main'  refused refs/heads/main "git checkout -qb cloud && echo x >>f && $CLOUD git commit -qam 'a cloud change' && git push -q origin cloud && git push -q origin cloud:main" 'git push -q origin :main'
push_case 'a shallow clone pushing onto main'              refused refs/heads/main "git checkout -qb cloud && echo x >>f && $CLOUD git commit -qam 'a cloud change' && echo y >>f && git commit -qam 'a person' && git push -q origin cloud && git clone -q --depth 1 --branch cloud \"file://\$PWD.git\" ../shallow && cd ../shallow && git config core.hooksPath \"$hooks\" && git push -q origin HEAD:main" 'git push -q origin :main' 'git fetch --unshallow'
push_case 'a clone git cannot ask whether it is shallow'  refused refs/heads/main "echo x >>f && git commit -qam 'a person' && printf 'refs/heads/main %s refs/heads/main %s\n' \$(git rev-parse HEAD HEAD~1) | GIT_DIR=/nonexistent '$hooks/pre-push' origin url" true 'fatal: not a git repository'
push_case 'a history git cannot read'                     refused refs/heads/main "git checkout -qb cloud && echo x >>f && $CLOUD git commit -qam 'a cloud change' && c=\$(git rev-parse HEAD) && echo y >>f && git commit -qam 'a person' && git push -q origin cloud && rm -f .git/objects/\${c:0:2}/\${c:2} && git push -q origin HEAD:main" 'git push -q origin :main' 'Repair the clone'
push_case 'a cloud merge: no rebase is offered'           refused refs/heads/main "git checkout -qb cloud side && $CLOUD git merge -q --no-ff --no-commit main && echo merged-only >h && git add h && $CLOUD git commit -qm 'a cloud merge' && git push -q origin cloud:main" true 'carries a merge'

echo '== a push to main: what the hook lets through'
push_case 'a person'"'"'s commit to main'                       landed  refs/heads/main 'echo x >>f && git commit -qam "a person" && git push -q origin main'
push_case 'a cloud commit to a branch not main'           landed  refs/heads/cloud "git checkout -qb cloud && echo x >>f && $CLOUD git commit -qam 'a cloud change' && git push -q origin cloud"

echo '== a push to main: the printed way on, run as printed, lands'
# The refusal's way-on lines are run as printed, from where the case
# stands, and then the push lands with this clone's user as committer.
WAY='! git push -q "${2:-origin}" "$1" 2>"$HOME_OUT" && sed -n "s/^  \\(git .*\\)\$/\\1/p" "$HOME_OUT" >"$HOME_OUT.sh" && grep -q . "$HOME_OUT.sh" && bash -e "$HOME_OUT.sh" >/dev/null 2>&1'
export HOME_OUT=$scratch/way
push_case 'on main: the way on lands'                     landed  refs/heads/main "echo x >>f && $CLOUD git commit -qam 'a cloud change' && bash -c '$WAY' _ main && [[ \$(git log -1 --format=%cn) == breaker ]]"
push_case 'from another checkout: the way on lands'       landed  refs/heads/main "git checkout -qb cloud && echo x >>f && $CLOUD git commit -qam 'a cloud change' && git checkout -q main && bash -c '$WAY' _ cloud:main && [[ \$(git log -1 --format=%cn) == breaker ]]"
push_case 'to a remote path with a space: the way on lands'  landed  refs/heads/main "ln -s \"\$PWD.git\" \"\$PWD sp.git\" && echo x >>f && $CLOUD git commit -qam 'a cloud change' && bash -c '$WAY' _ main \"\$PWD sp.git\" && grep -qF \"'\$PWD sp.git'\" \"\$HOME_OUT.sh\" && [[ \$(git log -1 --format=%cn) == breaker ]]"
push_case 'to a remote with no main: the way on lands'    landed  refs/heads/main "echo x >>f && $CLOUD git commit -qam 'a cloud change' && bash -c '$WAY' _ main && [[ \$(git log -1 --format=%cn) == breaker ]]" 'git push -q origin :main'

echo '== a push to main: a step'"'"'s close made where no hook ran'
# git commit-tree runs no hook, so the push is the first to read its close.
REFUSAL="pre-push: a step's close names its outside reviews"
PUSH_TREE='c=$(git commit-tree -p HEAD -m "close: a step" -m "$line" -m "Step: a-step" "HEAD^{tree}") && git update-ref refs/heads/main "$c" &&'
push_case 'a close by commit-tree naming no review'       refused refs/heads/main "line=reviewed && $PUSH_TREE git push -q origin main" true 'Review: <sha>'
push_case 'the refusal names the close'                   refused refs/heads/main "line=reviewed && $PUSH_TREE git push -q origin main" true ' close: a step'
push_case 'an unnamed close under a later commit'         refused refs/heads/main "line=reviewed && $PUSH_TREE echo x >>f && git commit -qam after && git push -q origin main" true ' close: a step'
push_case 'a close on main, pushed from another checkout'  refused refs/heads/main "line=reviewed && $PUSH_TREE git checkout -q side && git push -q origin main" true 'from main'
push_case 'a close by commit-tree naming its review'      landed  refs/heads/main "$SAVE && line=\"Review: \$(git rev-parse HEAD)\" && $PUSH_TREE git push -q origin main"
push_case 'a push whose messages cannot be read'          refused refs/heads/main 'echo x >>f && git commit -qam "a person" && TMPDIR=/nonexistent git push -q origin main' true 'could not be read'

# ---- CI's committer check (C186: what slips past the hook) ----------------
# `tools/committer-check.sh <before> <after>`, as the Committer workflow
# runs it on each push to main, read in a fresh repository: a push that
# carries a Claude committer fails the run by name, a person's passes, and
# a history it cannot read in full fails rather than passing as clean.
checker=$(cd "$(dirname "$hooks")" && pwd)/tools/committer-check.sh
# check_case <name> <reported|clean|unread|unnamed> <shell command; $CHECK runs the check>
check_case() {
  local name=$1 want=$2 cmd=$3 out status wrong=''
  start "$name" || return
  out=$(CHECK=$checker bash -c "$cmd" 2>&1); status=$?
  case $want in
    reported) ((status == 1)) || wrong+=" it exited $status;"; [[ $out == *'COMMITTER main took a commit whose committer is Claude'* ]] || wrong+=' it did not name the rule;' ;;
    unnamed)  ((status == 1)) || wrong+=" it exited $status;"; [[ $out == *'CLOSE   '*'Review: <sha>'* ]] || wrong+=' it did not name the close;' ;;
    clean)    ((status == 0)) || wrong+=" it exited $status;"; [[ $out == 'ok      committer'* ]] || wrong+=' it did not say ok;' ;;
    unread)   ((status == 2)) || wrong+=" it exited $status;"; [[ $out == *'committer-check:'* ]] || wrong+=' it did not say why;' ;;
  esac
  if [[ -z $wrong ]]; then
    printf 'ok      %-52s %s: %s\n' "$name" "$want" "$(clip <<<"$out")"; pass=$((pass+1))
  else
    printf 'FAIL    %-52s wanted %s, but%s got:\n%s\n' "$name" "$want" "$wrong" "$(sed 's/^/          /' <<<"$out")"; failed=$((failed+1))
  fi
}

echo '== CI: a push to main carrying a Claude committer fails the run (C186)'
check_case 'a cloud commit in the push'                    reported "b=\$(git rev-parse HEAD) && echo x >>f && $CLOUD git commit -qam 'a cloud change' && \"\$CHECK\" \$b HEAD"
check_case 'a cloud commit under a person'"'"'s'                reported "b=\$(git rev-parse HEAD) && echo x >>f && $CLOUD git commit -qam 'a cloud change' && echo y >>f && git commit -qam 'a person' && \"\$CHECK\" \$b HEAD"
check_case 'a new branch: before is zeros'                 reported "echo x >>f && $CLOUD git commit -qam 'a cloud change' && \"\$CHECK\" 0000000000000000000000000000000000000000 HEAD"
check_case 'a force push: before is gone'                  reported "echo x >>f && $CLOUD git commit -qam 'a cloud change' && \"\$CHECK\" 1111111111111111111111111111111111111111 HEAD"
check_case 'a person'"'"'s commit in the push'                  clean    "b=\$(git rev-parse HEAD) && echo x >>f && git commit -qam 'a person' && \"\$CHECK\" \$b HEAD"
check_case 'a cloud commit before the push is not read'    clean    "echo x >>f && $CLOUD git commit -qam 'a cloud change' && b=\$(git rev-parse HEAD) && echo y >>f && git commit -qam 'a person' && \"\$CHECK\" \$b HEAD"
check_case 'a shallow clone'                               unread   "git clone -q --depth 1 \"file://\$PWD\" ../shallow-ci && cd ../shallow-ci && \"\$CHECK\" 0000000000000000000000000000000000000000 HEAD"
check_case 'a history git cannot read'                     unread   "echo x >>f && $CLOUD git commit -qam 'a cloud change' && c=\$(git rev-parse HEAD) && echo y >>f && git commit -qam 'a person' && rm -f .git/objects/\${c:0:2}/\${c:2} && \"\$CHECK\" 0000000000000000000000000000000000000000 HEAD"

# The same run reports a close made where no hook ran, here by commit-tree.
TREE_CLOSE='c=$(git commit-tree -p HEAD -m "close: a step" -m "$line" -m "Step: a-step" "HEAD^{tree}") && "$CHECK"'
check_case 'a close by commit-tree naming no review'       unnamed  "line=reviewed && $TREE_CLOSE HEAD \$c"
check_case 'a close by commit-tree naming its review'      clean    "$SAVE && line=\"Review: \$(git rev-parse HEAD)\" && $TREE_CLOSE HEAD \$c"
check_case 'a close whose review'"'"'s directory is gone'     clean    "$SAVE && line=\"Review: \$(git rev-parse HEAD)\" && git rm -rq roadmap/reviews && git commit -qm gone && [[ ! -e roadmap/reviews ]] && $TREE_CLOSE HEAD \$c"
check_case 'a close naming itself, by an amend'            unnamed  "$SAVE && git commit -q --amend -m \"close: a step${nl}${nl}Review: \$(git rev-parse HEAD)$STEP\" && \"\$CHECK\" HEAD~1 HEAD"
check_case 'before is zeros: older closes are not read'    clean    "line=reviewed && $TREE_CLOSE 0000000000000000000000000000000000000000 \$c"

# ---- a read that fails is a refusal -------------------------------------
# fault_case <name> <fixture command> <command that must fail>
# The command is run again and again, its utilities' calls failing one at
# a time, until a run has no call left to fail; not one run may exit 0. So
# a read whose failure passes for "nothing to refuse" is found wherever it
# is written.
fault_case() {
  local name=$1 pre=$2 cmd=$3 i=0 out status wrong=''
  start "$name" "$pre" || return
  while ((i < 200)); do
    i=$((i+1)); export CALLS=$repo.calls$i; mkdir "$CALLS"
    out=$(PATH=$SHIM:$PATH FAIL_AT=$i bash -c "$cmd" 2>&1); status=$?
    ((status != 0)) || wrong+="${nl}          passed where this failed: $(cat "$CALLS.failed" 2>/dev/null || echo nothing)"
    [[ -d $CALLS/$i ]] || { mkdir "$CALLS/$i" || wrong+=' its calls could not be counted;'; break; }
  done
  ((i > 1 && i < 200)) || wrong+=" it met $((i-1)) calls;"
  if [[ -z $wrong ]]; then printf 'ok      %-52s refused: each of %d calls failed in turn\n' "$name" $((i-1)); pass=$((pass+1))
  else printf 'FAIL    %-52s %s\n' "$name" "$wrong"; failed=$((failed+1)); fi
}
TREE='git commit-tree -p HEAD "HEAD^{tree}" -m "close: a step"'
UNNAMED="git update-ref refs/heads/main \$($TREE -m 'Step: a-step')"
MISNAMED="git update-ref refs/heads/main \$($TREE -m \"Review: \$(git rev-parse HEAD)\" -m 'Step: a-step')"
CLAUDES="echo x >>f && $CLOUD git commit -qam 'a cloud change'"
SHALLOW='git clone -q --depth 1 "file://$PWD" s'
ZEROS=0000000000000000000000000000000000000000
PUSHED='printf "refs/heads/main %s refs/heads/main %s\n" $(git rev-parse HEAD HEAD~1) >pushed'

echo '== a read that fails is a refusal'
fault_case 'commit-msg: a close naming no review'          "printf 'close\n\nStep: a-step\n' >m" "cp m m2 && '$hooks/commit-msg' m2"
fault_case 'commit-msg: a close naming one that saved none' "printf 'close\n\nReview: %s\nStep: a-step\n' \$(git rev-parse HEAD) >m" "cp m m2 && '$hooks/commit-msg' m2"
fault_case 'pre-push: a close naming no review'            "$UNNAMED && $PUSHED" "'$hooks/pre-push' origin url <pushed"
fault_case 'pre-push: a close naming one that saved none'  "$MISNAMED && $PUSHED" "'$hooks/pre-push' origin url <pushed"
fault_case 'pre-push: a Claude committer'                  "$CLAUDES && $PUSHED" "'$hooks/pre-push' origin url <pushed"
fault_case 'pre-push: a shallow clone'                     "$SHALLOW && printf 'refs/heads/main %s refs/heads/main $ZEROS\n' \$(git rev-parse HEAD) >pushed" "cd s && '$hooks/pre-push' origin url <../pushed"
fault_case 'CI: a close naming no review'                  "$UNNAMED" "'$checker' HEAD~1 HEAD"
fault_case 'CI: a close naming one that saved none'        "$MISNAMED" "'$checker' HEAD~1 HEAD"
fault_case 'CI: a Claude committer'                        "$CLAUDES" "'$checker' HEAD~1 HEAD"
fault_case 'CI: a shallow clone'                           "$SHALLOW" "cd s && '$checker' $ZEROS HEAD"
fault_case 'CI: before is gone'                            true "'$checker' 1111111111111111111111111111111111111111 HEAD"
fault_case 'CI: before is empty'                           true "'$checker' '' HEAD"

# The check runs only where a workflow runs it: Committer, on each push
# to main, with the push's before and after, reading the whole history.
wf=$(dirname "$hooks")/.github/workflows/committer.yml
wrong=''
[[ -f $wf ]] || wrong+=' no committer.yml;'
if [[ -f $wf ]]; then
  grep -qE '^  push:$' "$wf" && grep -qE '^    branches: \[main\]$' "$wf" || wrong+=' it does not run on a push to main;'
  grep -qF 'fetch-depth: 0' "$wf" || wrong+=' it does not check out the whole history;'
  grep -qF 'BEFORE: ${{ github.event.before }}' "$wf" && grep -qF 'AFTER: ${{ github.sha }}' "$wf" || wrong+=' it does not pass the push'"'"'s before and after;'
  grep -qF 'run: tools/committer-check.sh "$BEFORE" "$AFTER"' "$wf" || wrong+=' no step runs the check;'
  ! grep -q 'cancel-in-progress: true' "$wf" || wrong+=' a later push would cancel it;'
fi
if [[ -z $wrong ]]; then printf 'ok      %-52s %s\n' 'the Committer workflow runs the check on main' 'present'; pass=$((pass+1))
else printf 'FAIL    %-52s%s\n' 'the Committer workflow runs the check on main' "$wrong"; failed=$((failed+1)); fi

# ---- the harness itself --------------------------------------------------
# With no scratch repository, a case function reports and runs neither git
# nor a shell command: each one here is called where `fresh` fails.
for f in $(compgen -A function | grep '_case$'); do
  out=$(fresh() { false; }; git() { echo RAN; }; bash() { echo RAN; }; "$f" "$f" landed person true true 2>&1)
  if [[ $out == FAIL*'was not made'* && $out != *RAN* ]]; then printf 'ok      %-52s stops\n' "$f with no scratch repository"; pass=$((pass+1))
  else printf 'FAIL    %-52s went on:\n%s\n' "$f with no scratch repository" "$out"; failed=$((failed+1)); fi
done

# Run with a relative TMPDIR, the script finds its scratch directory after
# it has left the one it started in, as the hooks it runs find theirs, and
# removes it.
mkdir -p "$scratch/rel/tmp"
out=$(cd "$scratch/rel" && TMPDIR=./tmp "$self" --one 2>&1); status=$?
left=$(ls -A "$scratch/rel/tmp")
if ((status == 0)) && [[ -z $left ]]; then printf 'ok      %-52s works and is removed\n' 'a relative TMPDIR'; pass=$((pass+1))
else printf 'FAIL    %-52s exit %d, left "%s", got:\n%s\n' 'a relative TMPDIR' "$status" "$left" "$out"; failed=$((failed+1)); fi

# A shim that finds no slot to count its call in stops, and says so by 3:
# where no slot can be made, and where every one is taken.
mkdir "$scratch/full" "$scratch/full"/{1..200}
for calls in none full; do
  CALLS=$scratch/$calls FAIL_AT=0 python3 -Ic 'import subprocess, sys; sys.exit(subprocess.run(sys.argv[1:], timeout=5).returncode)' "$SHIM/cat" /dev/null 2>/dev/null; status=$?
  if ((status == 3)); then printf 'ok      %-52s stops\n' "a shim with no slot to take ($calls)"; pass=$((pass+1))
  else printf 'FAIL    %-52s exit %d\n' "a shim with no slot to take ($calls)" "$status"; failed=$((failed+1)); fi
done

echo
printf '%d ok, %d failed\n' "$pass" "$failed"
((failed == 0))
