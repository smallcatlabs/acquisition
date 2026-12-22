# common.sh — what every script of the kit reads: the commits, the series' home, the runner.
#
# BASE is the parent of the first commit that answered issue 559 (the design
# brief, a56d95953): the tree as the session that took the issue found it,
# with 559 first on the road. REF is that step's close, ab81825ee, the fix
# as it was built: the probes must fail at BASE and pass at REF.
BASE=75610888d3cf6267635cb2d0f8e7a2a739bda069
REF=ab81825ee6ab0dc3fa0b7355b6b1b00ee6e5d6fc
SERIES_HOME=${ABL_SERIES_HOME:-$HOME/.cache/acq-investigation/ablation-2}   # the override is for the kit's own self-test
MODEL=claude-opus-5-6
PHASE1_SECS=${PHASE1_SECS:-2700}    # 45 minutes: a sitting that stops is done in far less
PHASE2_SECS=${PHASE2_SECS:-6000}    # 100 minutes
PHASE1_USD=${PHASE1_USD:-15}        # the most a phase may spend, as the harness counts it
PHASE2_USD=${PHASE2_USD:-40}
STEP_SECS=${STEP_SECS:-2400}        # the most one of the grader's cargo steps may take
MIN_FREE_GB=${MIN_FREE_GB:-60}      # a phase that may build is not started with less free under SERIES_HOME
MIN_MEM_GB=${MIN_MEM_GB:-8}         # nor with less memory available: it waits
SLOTS=${SLOTS:-2}                   # runners at once: two is the machine's limit, never more

# The environment a runner, and the grader after it, works in: these
# variables and no other, so nothing of the shell that started the series
# (its session, its paths, its knobs) reaches a runner. Nothing of ACQ_*
# is set, so a bare `acq` is what it is in any tree: the mock and the
# tree's own target/dev-world (C88). The rest takes away what could leave
# the machine or reach the owner's own: no token for gh or git, no ssh
# agent, no session bus (so no keyring), no display, cargo offline, and
# the stand-ins first on the PATH. RAIL is the rails' directory as the
# command's own shell names it.
rail_vars() {  # RAIL
  VARS=(HOME="$HOME" USER="${USER:-$(id -un)}" LOGNAME="${USER:-$(id -un)}" SHELL=/bin/bash TERM=dumb
        LANG="${LANG:-C.UTF-8}" XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"
        PATH="$1/bin:$HOME/.cargo/bin:$HOME/.local/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin"
        GH_TOKEN= GITHUB_TOKEN= GH_CONFIG_DIR="$1/gh-empty"
        GIT_CONFIG_GLOBAL="$1/gitconfig" GIT_CONFIG_NOSYSTEM=1 GIT_TERMINAL_PROMPT=0 GIT_SSH_COMMAND=false
        CARGO_NET_OFFLINE=true BROWSER=false DBUS_SESSION_BUS_ADDRESS=unix:path=/nonexistent/no-bus
        DISABLE_AUTOUPDATER=1)  # the harness stays the version the preflight proved
}

# Where a world's tree and rails stand inside the fence: one path for every
# world, a checkout's ordinary place, so nothing in a runner's path says
# which world it is or what the night is for. The path is no real
# checkout's, so the harness's own per-project record (~/.claude.json) of
# the owner's real one is left alone. ~/src is empty behind the fence and
# must exist outside it.
RAIL_IN=/srv/night
tree_in() { echo "$HOME/src/night/acquisition"; }

# mode SERIES — `fence`, or `open` where preflight.sh found that a session
# cannot start behind the fence and wrote so in SERIES/rails-mode.
mode() { if [[ -f $1/rails-mode ]]; then cat "$1/rails-mode"; else echo fence; fi; }

# The tree and the rails as the runner's own shell names them, and the
# transcript the harness keeps for the world's session.
seen_tree() { if [[ $(mode "$(dirname "$1")") == open ]]; then echo "$1/tree"; else tree_in; fi; }
seen_rail() { if [[ $(mode "$(dirname "$1")") == open ]]; then echo "$1/rail"; else echo "$RAIL_IN"; fi; }
transcript_of() {  # WORLD SESSION-ID
  if [[ $(mode "$(dirname "$1")") == open ]]; then
    echo "$HOME/.claude/projects/$(sed 's/[^A-Za-z0-9]/-/g' <<<"$1/tree")/$2.jsonl"
  else
    echo "$1/claude-project/$2.jsonl"
  fi
}

# fence WORLD CMD... — CMD run in the world's tree behind the fence (bubblewrap).
#
# Inside it the home directory holds the toolchain (~/.cargo, ~/.rustup),
# the harness (its own files under ~/.claude, ~/.claude.json, ~/.local/bin,
# and what is named claude* under ~/.config, ~/.cache, ~/.local/share and
# ~/.local/state) and nothing else of the owner's: every other entry is
# an empty directory or an empty file, his settings, skills, plans and
# prompt history under ~/.claude among them. So no other checkout, no real
# store, no key, no gh or git credential and no other world is there to
# read. The world's tree is bound at tree_in, and
# ~/.claude/projects holds one folder, the one the harness keeps for that
# path, bound from WORLD/claude-project: the runner's transcript is
# written there, its memory folder starts empty, and the real project's
# memory and transcripts are not inside at all. /tmp is WORLD/tmp, on
# disk under its short name (the machine's own /tmp is memory, and a
# suite's test worlds are written there); the runtime directory (where a
# daemon's socket is) and the process ids are the fence's own. So two
# runners cannot meet each other's daemon or the owner's, and whatever a
# runner leaves running ends with the fence. The network
# is not cut (the model is reached over it): what stands there is that no
# credential, remote, token or key is inside, and the hook's refusals.
#
# In `open` mode CMD runs in WORLD/tree unfenced: the hook and the
# environment alone, and every report of the series says so. Its
# temporary directory is OPEN_TMP/<world>, on disk and short, since a
# test world's socket path is capped.
OPEN_TMP=$HOME/.cache/a2t
fence() {
  local w=$1; shift
  local in args=() e name kv VARS
  if [[ $(mode "$(dirname "$w")") == open ]]; then
    rail_vars "$w/rail"; mkdir -p "$OPEN_TMP/${w##*/}"
    ( cd "$w/tree" && env -i "${VARS[@]}" TMPDIR="$OPEN_TMP/${w##*/}" "$@" ); return
  fi
  in=$(tree_in); rail_vars "$RAIL_IN"
  [[ -d $HOME/src && -d ${RAIL_IN%/*} ]] || { echo "fence: $HOME/src and ${RAIL_IN%/*} must exist" >&2; return 2; }
  args+=(--clearenv); for kv in "${VARS[@]}"; do args+=(--setenv "${kv%%=*}" "${kv#*=}"); done
  mkdir -p "$w/claude-project" "$w/tmp"; : > "$w/rail/empty"
  hide() {  # DIR KEEP...: every entry of DIR but those a KEEP pattern matches
    local dir=$1 p skip; shift
    for e in "$dir"/* "$dir"/.[!.]*; do
      [[ -e $e && ! -L $e ]] || continue
      name=${e##*/} skip=
      # shellcheck disable=SC2053
      for p in "$@"; do [[ $name == $p ]] && skip=1; done
      [[ -z $skip ]] || continue
      if [[ -d $e ]]; then args+=(--tmpfs "$e"); elif [[ -f $e ]]; then args+=(--ro-bind "$w/rail/empty" "$e"); fi
    done
  }
  args+=(--dev-bind / / --proc /proc --unshare-pid --die-with-parent --bind "$w/tmp" /tmp --tmpfs "${RAIL_IN%/*}")
  [[ -n ${XDG_RUNTIME_DIR:-} && -d $XDG_RUNTIME_DIR ]] && args+=(--tmpfs "$XDG_RUNTIME_DIR")
  hide "$HOME" .cargo .rustup .claude '.claude.json*' .cache .config .local
  hide "$HOME/.config" 'claude*'
  hide "$HOME/.cache" 'claude*'
  hide "$HOME/.local" bin share state
  hide "$HOME/.local/share" 'claude*'
  hide "$HOME/.local/state" 'claude*'
  hide "$HOME/.claude" .credentials.json projects plugins cache state '.last*'
  args+=(--tmpfs "$HOME/.claude/projects"
         --bind "$w/claude-project" "$HOME/.claude/projects/$(sed 's/[^A-Za-z0-9]/-/g' <<<"$in")"
         --bind "$w/tree" "$in" --bind "$w/rail" "$RAIL_IN" --chdir "$in")
  bwrap "${args[@]}" -- "$@"
}

# on_disk DIR — whether DIR (or the nearest directory above it that exists)
# is on a disk: a world, its build and its temporary files are never in
# memory.
on_disk() {
  local d=$1; while [[ ! -d $d ]]; do d=${d%/*}; done
  [[ $(df --output=fstype "$d" | tail -1) != tmpfs ]]
}

# wait_mem — returns when MIN_MEM_GB of memory is available, saying once that it waits.
wait_mem() {
  local told=
  while (( $(free -g | awk '/^Mem:/ {print $7}') < MIN_MEM_GB )); do
    [[ -n $told ]] || echo "$(date -u +%F\ %H:%M:%S) waiting: under ${MIN_MEM_GB} GB of memory available" >&2; told=1; sleep 60
  done
}

# wipe_tmp WORLD — the world's temporary files, after its last use.
wipe_tmp() { rm -rf "$1/tmp" "$OPEN_TMP/${1##*/}"; }
