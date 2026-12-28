#!/usr/bin/env bash
# gate-breakers.sh — proves tools/gate.sh refuses what it claims to, by
# staging each refusal and watching it fail: a stage name it does not
# know, a broken intra-doc link, the fixture switch reaching a stage, a
# working tree its stages changed, a feature pin taken out, a release matrix row the
# features stage cannot read, and cargo failing under it, the
# Windows-target clippy where its target is not installed and the compiler
# it names on each host, an executable cargo writes under another name
# than the gate hashed, a stage that skips a check passing as one that
# ran it, and the
# verdict record, which a run appends and whose failure leaves the exit
# status as the stages made it. Beside the gate it holds one step of
# release.yml, the draft, which nothing else runs before a tag is pushed.
#
# A refusal is evidence only when it names the property, so each case
# states the words the gate must print; a case that passes states the
# words of the green verdict. A case that needs a stage to do something
# edits the gate's stage command by an exact-once substitution, as
# `arch-check-breakers.sh` edits its tool, and runs a selection that
# builds no Rust; an edit that does not apply, or leaves the gate
# unparseable, fails the suite instead of passing as a refusal. Every
# case restores the files it touched from copies and compares them byte
# for byte — never `git checkout`, which discards uncommitted work — and
# a trap restores on any exit. Every case's gate writes its record under
# the suite's scratch, never to the clone's own: a staged refusal is no
# verdict on a tree. Run it when a stage or a refusal is added to
# gate.sh; CI runs it beside the gate, not in it.
set -uo pipefail
cd "$(dirname "$0")/.."
unset ACQ_UPDATE_FIXTURES   # the suite's own shell sets nothing a case did not

# The paths the tree cases create and every restore removes, named once:
# a path already there is someone's, so the suite refuses to start.
owned=(zz-gate-breaker.txt target/zz-gate-breaker.txt)
for p in "${owned[@]}"; do
  if [[ -e $p || -L $p ]]; then
    echo "refusing to start: $p exists, and the suite would delete it on every restore"; exit 2
  fi
done

scratch=$(mktemp -d "${TMPDIR:-/tmp}/acq-gate-breakers.XXXXXX")
# Copied and restored with their times (`cp -p`): cargo reads a member's
# source by its time, so a source put back newer than the build would
# rebuild every crate above it on the next gate.
PROTOCOL=crates/acquisition-protocol/src/lib.rs
files=(tools/gate.sh GLOSSARY.md crates/acquisition-cli/Cargo.toml Cargo.lock .github/workflows/release.yml "$PROTOCOL")
for f in "${files[@]}"; do mkdir -p "$scratch/keep/$(dirname "$f")"; cp -p "$f" "$scratch/keep/$f"; done
restore() {
  local f
  for f in "${files[@]}"; do
    cp -p "$scratch/keep/$f" "$f"
    cmp -s "$scratch/keep/$f" "$f" || { echo "RESTORE FAILED: $f"; exit 2; }
  done
  rm -f "${owned[@]}" "$scratch/verdicts.tsv"
}
trap 'restore; rm -rf "$scratch"' EXIT

# ---- edits ---------------------------------------------------------------
stage_does() {  # stage_does <stage> <command>: the stage's command replaced, exact once
  python3 - "$1" "$2" <<'PY'
import pathlib, re, sys
p = pathlib.Path('tools/gate.sh'); s = p.read_text()
line = re.compile(r'(?m)^    ' + re.escape(sys.argv[1]) + r'\) .* ;;$')
assert len(line.findall(s)) == 1, 'no one stage line for ' + sys.argv[1]
p.write_text(line.sub(lambda m: '    ' + sys.argv[1] + ') ' + sys.argv[2] + ' ;;', s))
PY
}
gate_edit() {  # gate_edit <old> <new>: an exact-once substitution in gate.sh
  python3 - "$1" "$2" <<'PY'
import pathlib, sys
p = pathlib.Path('tools/gate.sh'); s = p.read_text()
assert s.count(sys.argv[1]) == 1, 'edit anchor not found once: ' + sys.argv[1][:60]
p.write_text(s.replace(sys.argv[1], sys.argv[2]))
PY
}
docs_are() {  # docs_are <stage>...: the --docs selection replaced, so a case builds no Rust
  python3 - "$*" <<'PY'
import pathlib, sys
p = pathlib.Path('tools/gate.sh'); s = p.read_text(); a = 'DOCS=(diff docs arch trade bothy)\n'
assert s.count(a) == 1, 'the DOCS line is not there once'
p.write_text(s.replace(a, 'DOCS=(' + sys.argv[1] + ')\n'))
PY
}

# ---- the harness -----------------------------------------------------------
pass=0; failed=0
# The refusal's first line, cut to 90 characters, never inside one: `cut -c`
# cuts bytes under the C locale, and half an em dash makes the saved output
# binary to grep.
clip() { python3 -Ic 'import sys; print(sys.stdin.readline().rstrip("\n")[:90])'; }
run_case() {  # run_case <name> <refuse|pass> <pattern the output must contain> <setup> <gate command...>
  local name=$1 want=$2 pattern=$3 setup=$4; shift 4
  local out status
  if ! { gate_edit 'VERDICTS=runs/gate/verdicts.tsv' "VERDICTS=$scratch/verdicts.tsv" && $setup; } 2>"$scratch/setup.err"; then
    printf 'FAIL    %-52s the breaker did not apply: %s\n' "$name" "$(head -c 200 "$scratch/setup.err")"; failed=$((failed+1)); restore; return
  fi
  if ! bash -n tools/gate.sh 2>/dev/null; then
    printf 'FAIL    %-52s the breaker left the gate unparseable\n' "$name"; failed=$((failed+1)); restore; return
  fi
  out=$("$@" 2>&1); status=$?
  if [[ $want == refuse && $status -ne 0 && $out == *"$pattern"* ]] \
     || [[ $want == pass && $status -eq 0 && $out == *"$pattern"* ]]; then
    printf 'ok      %-52s %s: %s\n' "$name" "$want" "$(grep -m1 -F -- "$pattern" <<<"$out" | clip)"; pass=$((pass+1))
  else
    printf 'FAIL    %-52s wanted %s with "%s"; exit %d, got:\n%s\n' "$name" "$want" "$pattern" "$status" "$(sed 's/^/          /' <<<"$out")"
    failed=$((failed+1))
  fi
  restore
}
none() { :; }
gate=tools/gate.sh

echo '== a stage the gate does not know'
run_case 'an unknown stage under --only'                         refuse '--only takes one of: build'    none $gate --only bogus
run_case 'an unknown flag'                                       refuse 'tools/gate.sh --only <stage>'  none $gate --bogus
run_case 'the usage, whole'                                      pass   '--only <stage>  one stage, by its name in the table' none $gate --help
# The doc stage is in the full list, and selectable alone, as the Linux
# gate's doc job runs it.
doc_is_quick() { stage_does doc true; }
run_case 'the doc stage under --only'                            pass   'gate: green'  doc_is_quick $gate --only doc

echo '== the docs: a broken intra-doc link fails the doc stage, naming it (C196)'
# The stage's own command, run for real, in a target directory of the
# case's own (`gate-breakers` under the one cargo would use: a runner's
# own, or the ignored `target/`), so the clone's own builds are never
# touched and a runner that keeps its target directory keeps this one
# warm. The link is staged in the protocol crate, which links
# serde alone: its docs are among the first the stage builds, and cargo
# starts nothing after the first that fails, so a cold run builds little
# more than serde.
broken_link() {
  python3 - "$PROTOCOL" <<'PY'
import pathlib, sys
p = pathlib.Path(sys.argv[1]); s = p.read_text()
assert s.startswith('//! '), 'the protocol crate opens with no inner doc'
p.write_text('//! [`ZzGateBreaker`]\n' + s)
PY
}
run_case 'a link to no item'                                     refuse 'unresolved link to `ZzGateBreaker`' broken_link env CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-target}/gate-breakers" $gate --only doc

echo '== the fixture switch: set at any value, no stage sees it (#87)'
# The stage that would rewrite a golden is any stage: the gate unsets the
# switch for all of them, under any selection, whatever its value.
sees_no_switch() { stage_does diff '[[ -z ${ACQ_UPDATE_FIXTURES+x} ]] || { echo "the stage saw the switch"; false; }'; }
run_case 'a stage run with the switch set sees it unset'         pass   'gate: green'  sees_no_switch env ACQ_UPDATE_FIXTURES=1 $gate --only diff
run_case 'the same stage under --docs'                           pass   'gate: green'  sees_no_switch env ACQ_UPDATE_FIXTURES=0 $gate --docs
run_case 'the switch set empty, the same'                        pass   'gate: green'  sees_no_switch env ACQ_UPDATE_FIXTURES= $gate --only diff

echo '== the tree: a stage that changed it fails the gate, naming each path (#87)'
# The `diff` stage stands for any stage, a test run among them; the
# selection is `diff` then `tree`.
writes() { docs_are diff tree && stage_does diff "$1"; }   # writes <the stage's command>
dirty_glossary() { printf 'a session edit\n' >>GLOSSARY.md; }
appends()        { writes 'printf x >>GLOSSARY.md'; }
creates()        { writes 'printf x >zz-gate-breaker.txt'; }
deletes()        { writes 'rm GLOSSARY.md'; }
ignored()        { writes 'mkdir -p target && printf x >target/zz-gate-breaker.txt'; }   # a fresh clone has no target/
rewrites_dirty() { dirty_glossary && appends; }
leaves_dirty()   { dirty_glossary && writes true; }
run_case 'a stage dirties a clean tracked file'                  refuse $'M\tGLOSSARY.md'         appends        $gate --docs
run_case 'a stage creates a file git does not ignore'            refuse $'A\tzz-gate-breaker.txt' creates        $gate --docs
run_case 'a stage deletes a tracked file'                        refuse $'D\tGLOSSARY.md'         deletes        $gate --docs
run_case 'a stage rewrites a file already dirty'                 refuse $'M\tGLOSSARY.md'         rewrites_dirty $gate --docs
run_case 'a tree dirty before the gate, left as found'           pass   'gate: green'              leaves_dirty   $gate --docs
run_case 'a stage writes under an ignored path'                  pass   'gate: green'              ignored        $gate --docs
no_snapshot() { gate_edit 'git write-tree)' 'git write-treee)'; }
run_case 'a snapshot that cannot be taken'                       refuse 'no snapshot of the working tree before the first stage' no_snapshot $gate --only tree
run_case 'the tree stage alone, on the tree as it stands'        pass   'gate: green'              none           $gate --only tree

echo '== the feature graphs: a test build that compiles a package otherwise fails, naming it (#124)'
# The CLI's rustix pin, taken out: cargo then drops its line from the
# lock, which the restore puts back with the manifest.
unpinned() {
  python3 - <<'PY'
import pathlib, re
p = pathlib.Path('crates/acquisition-cli/Cargo.toml'); s = p.read_text()
pin = re.compile(r'(?m)^rustix = .*\n')
assert len(pin.findall(s)) == 1, 'no one rustix pin'
p.write_text(pin.sub('', s))
PY
}
# The refusal names the locked version, read from the lock as it stands,
# so a Dependabot bump of rustix does not break the case.
rustix=$(awk '/^name = "rustix"$/ { getline; if ($3 ~ /^"1\./) { gsub(/"/, "", $3); print $3 } }' Cargo.lock)
run_case 'the rustix pin taken out'                              refuse "rustix $rustix: build"    unpinned       $gate --only features
# The release's targets are every triple release.yml names, in any YAML
# form: each case checks exactly the set it names.
FIVE="the release's 5 targets: aarch64-apple-darwin aarch64-unknown-linux-gnu x86_64-apple-darwin x86_64-pc-windows-msvc x86_64-unknown-linux-gnu"
SIX="the release's 6 targets: aarch64-apple-darwin aarch64-pc-windows-msvc aarch64-unknown-linux-gnu x86_64-apple-darwin x86_64-pc-windows-msvc x86_64-unknown-linux-gnu"
release_edit() {  # release_edit <old> <new>: an exact-once substitution in release.yml
  python3 - "$1" "$2" <<'PY'
import pathlib, sys
p = pathlib.Path('.github/workflows/release.yml'); s = p.read_text()
assert s.count(sys.argv[1]) == 1, 'edit anchor not found once: ' + sys.argv[1][:60]
p.write_text(s.replace(sys.argv[1], sys.argv[2]))
PY
}
WINDOWS_ROW='          - { os: windows-latest, target: x86_64-pc-windows-msvc }'
block_row() { release_edit "$WINDOWS_ROW" $'          - os: windows-latest\n            target: x86_64-pc-windows-msvc'; }
axis() { release_edit '        include:' $'        target: [aarch64-pc-windows-msvc]\n        include:'; }
no_triple() { printf 'name: Release\non: workflow_dispatch\n' >.github/workflows/release.yml; }
run_case 'the release rows inline, as they stand'                pass   "$FIVE"                    none           $gate --only features
run_case 'a release row in block form beside inline ones'        pass   "$FIVE"                    block_row      $gate --only features
run_case 'a matrix axis beside include'                          pass   "$SIX"                     axis           $gate --only features
run_case 'a release file naming no triple'                       refuse 'names no target triple'   no_triple      $gate --only features
# cargo failing under the stage is its failure, never a split to pin.
cargo_fails() { gate_edit '--target "$1" -e no-dev,features' '--target "zz-no-such-target" -e no-dev,features'; }
run_case 'cargo tree failing under the stage'                    refuse 'cargo tree could not read the feature graphs' cargo_fails $gate --only features

echo '== the Windows-target clippy: a target not installed fails the stage, naming the remedy (#106)'
# A target no toolchain has stands for one this host lacks; the stage
# fails before cargo runs, so the case builds no Rust.
no_target() { gate_edit 'WINDOWS_TARGET=x86_64-pc-windows-msvc' 'WINDOWS_TARGET=zz-no-such-target'; }
run_case 'the target not installed'                              refuse 'rustup target add zz-no-such-target' no_target $gate --only winclippy
# The stub only where it can run: on a Windows host the native tools.
# The target's check passes and
# cargo prints the compiler the stage named, so the cases build no Rust
# and need no target installed.
names_cc() {
  gate_edit 'if ! installed=$(rustup target list --installed 2>/dev/null) || ! grep -qx "$WINDOWS_TARGET" <<<"$installed"; then' 'if false; then' &&
    gate_edit 'cargo clippy --keep-going --workspace --all-targets --all-features --target "$WINDOWS_TARGET" -- -D warnings' \
      'sh -c '"'"'echo "the compiler: ${CC_x86_64_pc_windows_msvc:-native}"'"'"''
}
run_case 'a Mac or Linux host: the stub'                         pass   'the compiler: '"$PWD"'/tools/windows-cc-stub.sh' names_cc env -u OS $gate --only winclippy
run_case 'a Windows host: the native tools'                      pass   'the compiler: native'     names_cc env OS=Windows_NT $gate --only winclippy

echo '== the executables: read by the names cargo gives them, on Windows too (#697)'
# A cargo that names a target directory of the case's own and reports the
# four programs in it, as Windows does or as this host does, and builds
# nothing.
mkdir -p "$scratch/bin" "$scratch/t/debug"
cat >"$scratch/bin/cargo" <<'PY'
#!/usr/bin/env python3
import json, os, sys
windows = os.environ.get("OS") == "Windows_NT"
dir = os.environ["ZZ_TARGET"]
named = lambda path: path.replace("/", "\\") if windows else path
end = "\r\n" if windows else "\n"
if sys.argv[1] == "metadata":
    print(json.dumps({"target_directory": named(dir)}), end=end)
for a in ("acq", "acqd", "acq-mcp", "acq-desktop") if sys.argv[1] == "build" else ():
    exe = named(f"{dir}/debug/{a}" + (os.environ.get("ZZ_ENDS", ".exe" if windows else "")))
    print(json.dumps({"reason": "compiler-artifact", "executable": exe, "target": {"name": a, "kind": ["bin"]}}), end=end)
PY
chmod +x "$scratch/bin/cargo"
for a in acq acqd acq-mcp acq-desktop; do echo "$a" >"$scratch/t/debug/$a"; echo "$a" >"$scratch/t/debug/$a.exe"; done
stand_in=("PATH=$scratch/bin:$PATH" "ZZ_TARGET=$scratch/t")
run_case 'a Mac or Linux host: acq'                              pass   'gate: green'              none env -u OS "${stand_in[@]}" $gate --only artifacts
run_case 'a Windows host: acq.exe, named with backslashes'       pass   'gate: green'              none env "${stand_in[@]}" OS=Windows_NT $gate --only artifacts
run_case 'a program written under another name'                  refuse 'a configured or cross target writes elsewhere' none env "${stand_in[@]}" OS=Windows_NT ZZ_ENDS=.old $gate --only artifacts

echo '== the verdict record: a line per stage, and its failure never the verdict'
# The record's lines as the case reads them: their count, their fields,
# and each line's selection, stage and status; its exit is the gate's.
recorded() {
  local rc
  "$@"; rc=$?
  python3 -I - "$scratch/verdicts.tsv" <<'PY'
import re, sys
rows = [l.rstrip("\n").split("\t") for l in open(sys.argv[1], encoding="utf-8")]
shape = all(len(r) == 7 and re.fullmatch(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ", r[0]) and r[2] in ("clean", "dirty")
            and r[5].isdigit() and r[6].isdigit() for r in rows)
heads = {r[1] for r in rows}
print(f"record: {len(rows)} lines{', 7 fields each' if shape else ', NOT IN SHAPE'}, HEAD {' '.join(sorted(heads))}: "
      + " | ".join(f"{r[3]} {r[4]} {r[5]}" for r in rows))
PY
  return "$rc"
}
HEAD_SHORT=$(git rev-parse --short HEAD)
run_case 'a --docs run appends a line per stage'                 pass   "record: 5 lines, 7 fields each, HEAD $HEAD_SHORT: --docs diff 0 | --docs docs 0 | --docs arch 0 | --docs trade 0 | --docs bothy 0" none recorded $gate --docs
diff_fails() { stage_does diff false; }
run_case 'a failing stage is recorded with its status'           refuse "record: 1 lines, 7 fields each, HEAD $HEAD_SHORT: --only diff diff 1" diff_fails recorded $gate --only diff
unwritable() { gate_edit "VERDICTS=$scratch/verdicts.tsv" 'VERDICTS=/dev/null/verdicts.tsv'; }
unwritable_failing() { unwritable && diff_fails; }
run_case 'a record not written: a green gate stays green'        pass   $'the verdict below stands\ngate: green'  unwritable         $gate --only diff
run_case 'a record not written: a failing gate still fails'      refuse $'the verdict below stands\ngate: FAILED' unwritable_failing $gate --only diff

echo '== a skip is no pass'
# A stage that passes without a check it holds names it to the gate, and
# its row and the last line say so; the exit stays the stages'.
skips_one() { stage_does diff "echo 'one check of its own' >>\"\$GATE_SKIPS\""; }
run_case 'a stage that skips a check says so in its row'          pass   $'  skipped: one check of its own\ngate: green, with checks skipped in diff' skips_one $gate --only diff
run_case 'the trade stage with no clone of the export'            pass   'skipped: the drift line and the class, defence and forms tables (no poe1 clone at' none env "ACQ_CLONES=$scratch" $gate --only trade

echo '== the release draft: a pre-release tag is drafted as one, a plain tag as a full release (#640)'
# The step's own shell, cut from release.yml and run as the runner does
# (`bash -e`) where `gh` is a stub that prints its arguments: nothing
# reaches GitHub.
mkdir -p "$scratch/draft/bin" "$scratch/draft/dist"
printf '#!/bin/sh\necho "gh $*"\n' >"$scratch/draft/bin/gh"; chmod +x "$scratch/draft/bin/gh"
: >"$scratch/draft/dist/SHA256SUMS"
drafts() {  # drafts <tag>
  python3 -I - >"$scratch/draft/step.sh" <<'PY' || return
import pathlib, re, textwrap
s = pathlib.Path('.github/workflows/release.yml').read_text()
found = re.findall(r'(?m)^      - name: Draft the release\n(?:(?!      - ).*\n)*?        run: \|\n((?:          .*\n)+)', s)
assert len(found) == 1, 'no one step "Draft the release" with a run block'
print(textwrap.dedent(found[0]), end='')
PY
  (cd "$scratch/draft" && PATH="$PWD/bin:$PATH" GITHUB_REF_NAME=$1 GITHUB_REPOSITORY=owner/repo bash -e step.sh)
}
for tag in v1.0.0-alpha.2 v1.0.0-beta.1 v1.0.0-rc.1; do
  run_case "$tag"                                                pass   '--draft --prerelease=true'  none drafts "$tag"
done
run_case 'v1.0.0'                                                pass   '--draft --prerelease=false' none drafts v1.0.0
echo
printf '%d ok, %d failed\n' "$pass" "$failed"
((failed == 0))
