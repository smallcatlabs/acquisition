#!/bin/bash
# first commit whose diff holds each phrase
cd .
f() { printf '%s | %s\n' "$1" "$(git log --reverse --format='%ad %h %s' --date=short -S"$1" ${2:+-- $2} | head -1 | cut -c1-140)"; }
f "Path of Exile 2 is partial" README.md
f "with empty bodies" README.md
f "not notarized" README.md
f "not symlink" README.md
f "over ssh" README.md
f "no installers, packages" README.md
f "does not set a sync policy" README.md
f "not till the login" README.md
f "show --basis" crates/acquisition-search/src/describe.rs
f "rebind" crates/acquisition-cli/src/cli.rs
f "alternate_art" crates/acquisition-search/reference/trade-catalogue-v1.toml
f "gem_transfigured" crates/acquisition-search/reference/trade-catalogue-v1.toml
f "one refresh a click" README.md
f "refresh a click" README.md
f "with several that is a new login" README.md
f "league of origin is not" crates/acquisition-search/src/describe.rs
f "keeps character, league and tab" README.md
f "until Ctrl-C" README.md
f "do not know which mods" 
f "Path of Exile 2 search is not read" crates/acquisition-search/reference/trade-catalogue-v1.toml
f "not known and never guessed" crates/acquisition-search/src/describe.rs
