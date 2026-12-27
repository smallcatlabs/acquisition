# Author's Note

This is an experimental rewrite of [acquisition-qt](https://github.com/smallcatlabs/acquisition-qt).

This project is changing rapidly, but still incomplete. For example, the desktop app only shows and refreshes your items so far, and the documentation is mainly for agents. All you get right now are a CLI, an MCP, that app, and the ability to run trade site searches against your own downloaded stash by copying and pasting search URLs as arguments. It will probably take several months of work to get this into a decent enough shape to seriously compete with the original acquisition, so I plan on maintaining both.

It is open source and built in the open, mostly with AI coding agents, but I am not taking code from outside yet: the design still changes every day, so pull requests are closed for now. Bug reports are very welcome as issues, and ideas and questions in [Discussions](https://github.com/smallcatlabs/acquisition/discussions). Most of the open issues are my working backlog, written for me and the agents, so do not let them put you off filing yours. `CONTRIBUTING.md` says more.

--@gerwaric

---

# Acquisition

Acquisition downloads your Path of Exile stash tabs and characters to
your own machine, where you can search them offline, price what you
want to sell, and render the forum shop pages that list it. This
release is the command line `acq`, the MCP server `acq-mcp` that lets
an AI agent do the same, the window `acq-desktop` that shows your items
to search and read, and the daemon `acqd` that sends every request to
Grinding Gear Games under their rate limits. It runs on macOS, Linux
and Windows, for Path of Exile 1; Path of Exile 2 follows at its
launch. The original desktop app, [acquisition-qt](https://github.com/smallcatlabs/acquisition-qt),
keeps working beside it.

You log in on GGG's own page. The tool keeps one refresh token in your
operating system's keyring and sends it nowhere but GGG. It never reads
the trade site and never posts to the forum: shop pages print to your
terminal and you paste them.

Development starts at `AGENTS.md`.

## Install

Each [release](https://github.com/smallcatlabs/acquisition/releases)
carries an archive per platform, holding `acq`, `acqd`, `acq-mcp`,
`acq-desktop`, the licences and the third-party notices, and
`SHA256SUMS`. This one is a pre-release, so GitHub does not mark it
latest. The `alpha.1` archives named below hold `acq`, `acqd` and
`acq-mcp`: `acq-desktop` arrives with `alpha.2`. Every
other file this page names is in the repository, not the archive.

| Platform | Archive |
| --- | --- |
| macOS, Apple silicon | `acquisition-1.0.0-alpha.1-aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `acquisition-1.0.0-alpha.1-x86_64-apple-darwin.tar.gz` |
| Linux x86_64 | `acquisition-1.0.0-alpha.1-x86_64-unknown-linux-gnu.tar.gz` |
| Linux ARM64 | `acquisition-1.0.0-alpha.1-aarch64-unknown-linux-gnu.tar.gz` |
| Windows x86_64 (and Windows on ARM, emulated) | `acquisition-1.0.0-alpha.1-x86_64-pc-windows-msvc.zip` |

On macOS and Linux, fetch it with your platform's name and
`SHA256SUMS` beside it, check it and unpack it:

```sh
curl -LO https://github.com/smallcatlabs/acquisition/releases/download/v1.0.0-alpha.1/acquisition-1.0.0-alpha.1-aarch64-apple-darwin.tar.gz
curl -LO https://github.com/smallcatlabs/acquisition/releases/download/v1.0.0-alpha.1/SHA256SUMS
shasum -a 256 -c --ignore-missing SHA256SUMS   # prints OK for the archive; on Linux, sha256sum -c --ignore-missing SHA256SUMS
tar -xzf acquisition-1.0.0-alpha.1-aarch64-apple-darwin.tar.gz
```

On Windows, in PowerShell, fetch the `.zip` and `SHA256SUMS`, check it
and extract it:

```powershell
Invoke-WebRequest -OutFile acquisition-1.0.0-alpha.1-x86_64-pc-windows-msvc.zip https://github.com/smallcatlabs/acquisition/releases/download/v1.0.0-alpha.1/acquisition-1.0.0-alpha.1-x86_64-pc-windows-msvc.zip
Invoke-WebRequest -OutFile SHA256SUMS https://github.com/smallcatlabs/acquisition/releases/download/v1.0.0-alpha.1/SHA256SUMS
(Get-FileHash acquisition-1.0.0-alpha.1-x86_64-pc-windows-msvc.zip).Hash -eq (Select-String -SimpleMatch acquisition-1.0.0-alpha.1-x86_64-pc-windows-msvc.zip SHA256SUMS).Line.Split(' ')[0]   # True
Expand-Archive acquisition-1.0.0-alpha.1-x86_64-pc-windows-msvc.zip
```

Keep the binaries together: `acq` starts the `acqd` beside it.
Put the directory on your `PATH`, or symlink `acq` into a directory that
is; the link is followed.

- **macOS**: the binaries are signed with a Developer ID and not
  notarized. Fetched with `curl` they run. A browser download is
  quarantined, and macOS refuses an unnotarized binary that is;
  `xattr -dr com.apple.quarantine <directory>` clears it.
- **Linux**: built on Ubuntu 22.04, so glibc 2.35 or newer. The login
  is kept in the Secret Service (GNOME Keyring, or KWallet), unlocked
  in your desktop session.
- **Windows**: the binaries are not signed, so Windows may show a
  SmartScreen prompt.
  Add the directory to your `PATH`; do not symlink `acq`. The commands
  `acq` prints are quoted for PowerShell 7.3 or newer
  (`winget install Microsoft.PowerShell`), and under Git Bash for a
  POSIX shell. In Windows PowerShell 5.1 run
  `$env:ACQ_SHELL = 'powershell5'`, and in cmd.exe `set ACQ_SHELL=cmd`,
  and they are quoted for that shell instead.

On every platform, run `acq` at your desktop, not over ssh: over ssh
the keyring is out of reach, and on Windows the daemon ends with the
session. From source: `ACQ_RELEASE_BUILD=1 cargo build --release`.
A build without that stamp is a development build: until
`ACQ_PROVIDER` and `ACQ_STORE_DIR` name others, it uses the stand-in
below and a store under its own `target/`, never yours.

## Log in

```sh
acq auth   # prints GGG's login link and asks your system to open it in your browser; --no-browser prints it alone
acq auth status   # who is logged in, and whether the keyring holds the login
```

Logging in is a person's act, in a browser. After it, `acq` and
`acq-mcp` start the daemon when a verb needs one, whoever runs them.
GGG is the provider unless
`ACQ_PROVIDER=mock` is set; with it, a built-in stand-in serves
made-up stashes and a login page that takes any name, for trying the
tool or an agent with no account. Without a keyring, a login lasts as
long as the daemon that holds it. A second login makes every verb
that reads an account's store or submits a job need `--account`.

## The window

`acq-desktop` shows one account's items in a window of their own, laid
out as acquisition-qt lays them out: the search form, the items listed
by tab or by item, and the picked item's card. It reads what has been
fetched into the store on this computer. What it writes there is what
`acq` writes to read it: a file the account lacks, and a file an older
release wrote brought to this release's format, which the older release
then cannot open. Its Update button is `acq refresh --older-than 1d` for
the league on screen: every tab and character never fetched, or fetched
over a day ago, until nothing is left to fetch, its progress and its end
said under the bar in the terminal's words, with Stop to cancel it. A
click starts a refresh, and the daemon where none runs, as `acq` does.

The button at the end of a tab's, a page's or a character's row fetches
that one, however recent: `acq refresh tabs ID` or `acq refresh
characters ID`. A map or unique tab's is `acq refresh tabs ID --pages`,
which can be many requests, so the window first says how many and gives
a button that starts them; and where Update finds nothing over a day old
it offers the whole league the same way. An offer is gone at your next
click for a refresh. Update fetches no pages of map and unique tabs.

If the daemon stops with a
refresh unfinished, the window says so within seconds and its button is
Update again: a click with anything left to fetch starts a daemon, which
goes on with that refresh. Where another daemon has taken its place before
the window looked, the refresh goes on with no click.

A new account needs no terminal: sign in, and the window looks up your
leagues and characters, as `acq leagues` and `acq characters` do, and
lists the leagues you have characters in, the others folded under them. Click
one: that is `acq refresh` for the league, every tab and every character of
it, less the pages of map and unique tabs. A second league is chosen in
the bar, once the store lists it, and
downloaded by Update. A large account can take a while; what has arrived is
listed as it comes, and what has not says it is not updated yet. An account that
signed in before with nothing fetched has a button for the look-up.

Its Sign in button is `acq auth`: it asks your system to open GGG's
login page in your own browser, shows the link in case no page appears,
and says it is waiting, five minutes by default. A window shows one
account for as long as it is open, and its bar names it. With no
account on this computer, or with several and none named by
`--account`, the window opens on Sign in and shows the first account
that signs in; with several that is a new login at each start, in place
of the one that account had. `acq accounts forget` stops listing an
account that is not used here. A login as another account says so and
leaves the window as it was. An account whose prices and sync policy
are not found in the store opens on Sign in too: signing in starts them
empty, so put a backup back first if you have one.

A refresh your agent or a terminal started shows there too, with its
own Stop. The window looks for one as it opens, when something new
lands in the store, at each click for a refresh, and while a refresh it
shows is open; one that begins and ends between two looks shows only as
changes in the list. Its report stays until you dismiss it or a click
for a refresh is accepted. The window contacts the daemon at those times and while a
login or that look-up waits, and at no other, so it never keeps an
unused daemon running. Closing the window stops no request already
handed to the daemon, but its own Update then goes no further: click
Update again to fetch the rest.

The list redraws by itself within seconds of the store changing,
whoever changed it: it stays scrolled where you left it, though items
that come or go above move the rows you see, and your pick stays while
the item is still in the league. The window reads no sync policy to
refresh and changes none, and does not price or render the shop; `acq`
does. A
window left open across an update of Acquisition says to close it and
open it again before it reaches a daemon.

Run `acq-desktop` and it opens on the leagues the store holds;
`--league <name>` opens it in one, in the realm your sync policy names
it in, and `--realm` names the realm where that leaves several.
`--account <name>` opens it in that account where there are several.
The window is an app window of a
Chromium-family browser (Chrome, Brave, Edge or Chromium; Windows has
Edge): the first it finds where it looks, or the one `--browser <path>`
names, on a browser profile made for the window and removed when it
ends. Closing the window ends the program. With none of those browsers
found, it asks your system to open the window in your default browser,
and serves it until Ctrl-C. `--no-window` opens nothing: it prints the
window's address, for a browser of your own on this computer, and
serves it until Ctrl-C; a login's link is then shown and opened
nowhere. `acq-desktop --help` lists its options.

## Your agent

`acq-mcp` is an MCP server over stdio. In Claude Code's `.mcp.json` or
Claude Desktop's configuration, with the path where you unpacked it:

```json
{
  "mcpServers": {
    "acquisition": { "command": "/path/to/acquisition/acq-mcp" }
  }
}
```

That is your own account. The server takes its knobs through `env`:
`"env": { "ACQ_PROVIDER": "mock" }` gives the agent the stand-in's
made-up stashes instead, after `ACQ_PROVIDER=mock acq auth`, and
`ACQ_STORE_DIR` there must match your `acq`'s: the store root, the
directory whose `mock/` or `ggg/` holds the databases (`store` under
the platform data dir when neither side sets it).

It shares the store and the daemon with `acq`, and its 31 tools do
what the CLI does: read the store (`search`, `describe`, `show`,
`tabs`, `characters`, `item_events`, `store_status`, `store_refused`, `accounts`,
`leagues`), keep searches (`saved_searches`, `saved_search_set`,
`saved_search_clear`),
price items and render the shop (`price_status`, `price_list`,
`price_show`, `price_set`, `price_clear`, `shop_render`,
`reference_currency`), refresh a league or a part of it (`refresh_plan`,
`apply_plan`), keep what you call fresh (`sync_policy`,
`set_sync_policy`, `policy_clear`), and run jobs
(`submit_job`, `list_jobs`, `job_status`, `job_result`, `cancel_job`,
`daemon_status`).

The store, saved-search and pricing tools need no daemon. The tools that fetch do,
and `acq-mcp` starts one where none is running, which
exits an hour after it goes idle, or as long as the idle knob under
"Knobs" sets (`acq daemon status` says which). When none is running,
start one:

```sh
acq auth check   # a daemon with your login back from the keyring
acq auth   # the same without a keyring
acq daemon status   # the daemon and its idle exit
```

## The tour

One line per verb. A verb's flags, defaults and meaning are its
`--help`; `CLI-REFERENCE.md` holds every one.

```sh
acq <verb> --help   # every verb's reference

# the session
acq auth [--no-browser]   # log in on GGG's page
acq auth status | check | logout   # live sessions, or with no daemon what one would restore; token check; logout, with no daemon running too where one account is known or `--account` names it
acq accounts [--expand]   # accounts this machine has logged into, ten and their count (no daemon)
acq accounts forget --account <name>   # stop listing one: logged out, none of its files deleted, listed again when it signs in again

# jobs: fetched through the daemon, which starts on demand; a route's first use, but profile's and leagues', sends a HEAD first, which teaches its limits when its answer reports them
acq profile   # profile
acq leagues   # the account's Path of Exile 1 leagues on pc
acq characters [--realm R]   # character list
acq character <name> [--realm R]   # equipment and inventory
acq stashes [--league L] [--realm R]   # tab list (PoE1 only)
acq stash <id> [--sub <id>] [--deep]   # one tab, optionally with substashes
acq refresh [--league L] [--realm R] [--older-than 6h | --never-fetched] [--max-requests N] [--plan [--expand]] [--json]   # fetch a league whole, every tab and every character, planning again as each round lands; a tab's pages are `refresh tabs --pages`; with no age it is all of it, however fresh, so give an age to go on after an interruption; --plan compiles offline, prints the plan and sends nothing, a running daemon adding its quote
acq refresh tabs [ID…] [--type T] [--name TEXT] [--folder TEXT] [--not-type T] [--not-name TEXT] [--not-folder TEXT] [--pages] [--older-than 6h | --never-fetched] [--max-requests N] [--plan]   # fetch the tabs named, or chosen by what the listing says, to the end: `--not-type MapStash --not-type UniqueStash` is every tab but those; --plan prints the plan and sends nothing
acq refresh characters [ID…] [--class C] [--name TEXT] [--not-class C] [--not-name TEXT] [--older-than 6h | --never-fetched] [--max-requests N] [--plan]   # the same for characters
acq refresh --plan=plan.json [--expand]   # a plan kept in a file, what `--plan --json` printed or its `plan` alone, said again to review
acq refresh --apply=plan.json   # fetch exactly that plan, once and as one round; an age or a budget is given where a plan is compiled, never beside a file
acq submit <kind> [--params JSON] [--detach]   # submit a job by kind
acq jobs [--watch] [--all]   # every job counted, ten open and ten finished listed (--all every one)
acq status <id>   # one job
acq result <id> [--wait]   # its payload, from disk if no daemon runs
acq cancel <id>   # cancel a subtree
acq set-priority <id> <n>   # change priority

# what you call fresh: the policy `acq shop render` judges its facts by, and the league a read takes unasked; it fetches nothing
acq policy [show]   # the sync policy in words, its revision and its JSON; each realm's leagues on disk, named or not
acq policy set '<json>'|-|@FILE [--if-revision N] [--replace]   # {"version":3,"realms":{"pc":{"leagues":{…}}}}: a realm is written whole, so name every league it keeps; realms not named are kept; prints what is now stored in words
acq policy keep --realm R --league L [--if-revision N]   # add one league, every tab and character of it, beside those the policy names; one it names already stays as it is

# pricing and the shop: offline, no daemon
acq reference currency [WORD] [--expand]   # the currency table
acq price status | list | show <target>   # listing state of a league; one target
acq price set <target> <type> [<amount> <currency>] [--if-revision N]   # set a price, with undo
acq price clear <target> [--if-revision N]   # remove a price, with undo
acq shop render [--size N] [--template FILE] [--page N] [--expand]   # forum pages to paste, omissions counted

# the store: no daemon, no network
acq leagues --stored [--expand]   # the league list last fetched, the newest start first, each league beside when it started, whether the policy names it and its tabs and characters on disk; then the leagues of other realms (poe2) known from what is on disk
acq tabs [--league L] [--realm R] [--type T] [--name TEXT] [--folder TEXT] [--not-type T] [--not-name TEXT] [--not-folder TEXT] [--older-than 6h | --never-fetched] [--limit N] [--expand]   # counts, then the ten tabs with the most items; --limit more, --expand all; the filter and age words are `acq refresh tabs`'s (an ID is not among them): under the same ones, at the same --realm and --league, the list counts what that refresh selects, and an --older-than adds to the refresh what a newer listing disputes, which no list shows
acq store characters [--realm R] [--league L] [--class C] [--name TEXT] [--not-class C] [--not-name TEXT] [--older-than 6h | --never-fetched] [--limit N] [--expand]   # counts, then ten characters: locations, ages and live items; --expand all; the filter and age words are `acq refresh characters`'s (an ID is not among them): under the same ones, at the same --realm and --league, the list counts what that refresh selects, and an --older-than adds to the refresh what a newer listing disputes, which no list shows
acq search [--realm R] ['<query>'] [--sort V [--desc]] [--value V …] [--limit N] [--fields icon,item] [--routes]   # item search, items as they lie in their place unless --sort names a value, a sum of several among them ('sum(pseudo.total_res, 2*"# to maximum Life")'), or an order word of a table's columns (--help names them, --describe answer says how each orders); a store of two realms needs --realm (pc, poe2, all)
acq search --place P … ['<query>']   # search those places alone, each stash/LEAGUE/ID (a tab with its pages) or character/ID; every count is theirs
acq search ['<query>'] --count KEY,… | --cross KEY,KEY [--sum V]   # the matches counted by key; line[:text,…] is the vocabulary
acq search --describe[=name,…|=~pattern|=all]   # the query language: an index, a slice by pattern, or entries whole
acq search --trade <URL|ID> | --trade-file <FILE|->   # a search of the PoE1 trade site, its URL or its query JSON, translated to a query, no network, with its link back to the site for you to open; query JSON can be asked in PoE2 too
acq saved list | show <ID|NAME> | clear <ID> [--if-revision N]   # saved searches (list the default): the world's, not an account's, each by its id
acq saved set [--id ID [--if-revision N]] [--name NAME] ['<query>' | --trade URL | --trade-file F] [--realm R] [--membership M]   # save a search or a trade site search, kept as given, or change one by its id, with undo
acq search --saved <ID|NAME> [--limit N]   # run a saved search, its query and scope the row's
acq show <id> [--body]   # one item as the search derives it; the stored body on request
acq store status | events [--hours N] | refused [id]   # path and counts; ingest events; malformed bodies
acq store rebuild   # re-extract derived columns from each item's own JSON, and drop what searches kept of the items, no daemon running
acq store backup <dir> | restore <dir>   # the facts with their history, the prices, the policy and the saved searches, kept in a directory; put back where the store lacks them, no daemon running

acq daemon status | stop   # inspect, closures included (no verb ends a closure); stop (a login not in the keyring goes too)
acq dash --json   # one snapshot of the running daemon: each rate-limit policy's windows, the routes with no policy or closed, the recent sends and errors
acq version [--json]   # build identity and sibling acqd
acq diagnose [--lines N]   # what a bug report needs, account names, paths and tokens replaced: read it, then paste it into the issue
```

Every command takes `--json`, and it is total: a failure is
`{"error":…,"kind":…}` on stdout with exit 1, its `offers` the commands
that would get past it as an answer's are the ones to send next, a refused command line the same with
`"kind":"usage"` and exit 2; a job that fails is its outcome record,
`outcome: "failure"` with `error`, not a refusal. Every command takes
`--account <username|name|uuid>` too, named each time: nothing
remembers it, neither the store nor the environment. Without it, a
verb that needs an account takes the one account known on disk; where
there are several, it refuses and names them, a job before any daemon
is reached (a logout then ends the one session a running daemon holds). The saved searches are the world's: `acq saved` needs no login,
and a new search naming no realm takes the realm its site search's
URL names, else the one realm the facts hold, the named account's or
else every known account's.

## Before the first command

- **The rate limit is the clock.** Every request waits its turn under
  GGG's limits, and on tabs the limit seen so far is thirty every five
  minutes, so a first sync of a few hundred tabs takes most of an hour.
  A hold can last five minutes; `acq jobs` shows each job's ETA.
- **What needs the daemon.** A job verb sends through it, prints
  GGG's JSON (progress on stderr) and writes what it fetched to the
  store; `auth`, `jobs`, `status`, `cancel` and `daemon` talk to it
  too. The store, search, pricing and shop verbs read the store without
  one and see only what was fetched. Your own writes are offline as
  well: `price set` and `policy set` write your prices and policy
  beside the facts.
- **The league your policy names, unless you name one.** Without
  `--league` or `--realm`, a verb that answers for one league takes the
  only one your sync policy names, or where it names none, the only one
  the store holds; `characters` and `character` take a realm alone, by
  the same rule. A refresh, and the MCP's `refresh_plan`, reads no
  policy, and takes the only league the store holds a tab or a fetched
  character in. Where your policy names another, `tabs` and `refresh`
  answer for different leagues, each saying which, until both are given
  the same `--realm` and `--league`.
  So a league you hold that your policy does not name is read by naming
  its realm and its league, and right after you point the policy at a
  new league, `tabs` answers for that one, with nothing fetched yet.
  What you name narrows it: `stash <id>`, `character <name>`, `refresh
  tabs <id>` and `price show` go where the store holds that tab, character
  or item, whatever the policy names. Over several, the verb is refused and nothing is read or sent;
  where naming a league or a realm settles it, the refusal gives a
  command for each of the first ten. A saved plan carries its own.
  `store characters` lists every league, and `acq leagues` yours on pc.
- **A new league.** `acq leagues --stored` reads the list last
  fetched with no daemon, the league that started last first, each
  beside when it started, whether your policy names it and what the
  store holds of it; `acq leagues` fetches the list anew, a new league
  among it the day it opens. That list is Path of Exile 1's on pc. A
  Path of Exile 2 league is known from your characters: `acq characters
  --realm poe2` fetches their list, and `acq leagues --stored` then names
  each league one is in. `acq refresh --realm <realm> --league <name>`
  fetches every tab and character of the new league, planning again as
  each round lands; the realm is `poe2` for a Path of Exile 2 league and
  `pc` for one on that list. Interrupted, it goes on with `--older-than
  6h`, which fetches only what is older or missing. To read a plan before
  it runs, add `--plan`: the first plan of a new league is its listings,
  one or two, and what they name is planned once they land. For `shop
  render` to say what is stale in it, `acq policy keep --realm <realm>
  --league <name>` adds it to the policy and leaves the others as they
  are. The first policy is written with `--if-revision 0` (the MCP's
  `if_revision: 0` the same), which lands only where none is stored, and
  `acq policy clear` undoes it; `policy set` writes a realm back whole,
  so name every league it keeps.
- **Your data stays on your machine**, under
  `~/Library/Application Support/com.smallcatlabs.acq` on macOS,
  `~/.local/share/acq` on Linux and `%APPDATA%\smallcatlabs\acq\data`
  on Windows, one database per account in `store/ggg` (`store/mock`
  for the stand-in); `acq store status` prints its path. The daemon's
  log is under `~/Library/Logs/acq`, `~/.local/state/acq/log` and
  `%LOCALAPPDATA%\smallcatlabs\acq\data\logs`; `acq daemon status`
  prints it.
- **After an update**, the next job command replaces the older build's
  daemon. `jobs`, `status` and `daemon status` only observe: they
  report a daemon and never start or replace one. The first
  command that reads your items, or the window as it opens, brings an
  older release's store to the new format. It is refused while that
  release's daemon still runs: stop it with `acq daemon stop`, or wait,
  since by default it exits after an idle hour.

## Knobs

| Knob | Default | Effect | Read in |
| --- | --- | --- | --- |
| `ACQ_PROVIDER=mock` | `ggg` (a development build: `mock`) | the built-in stand-in for GGG; the retired `ACQ_GGG` is refused | [provider.rs][provider] |
| `ACQ_STORE_DIR=<dir>` | `store` under the platform data dir (a development build: `target/dev-world` of its tree) | the store root (its `mock/` or `ggg/` holds the databases), and the daemon that serves it: one daemon per directory | [world.rs][world] |
| `ACQ_LOG_DIR=<dir>` | the platform log dir (a development build: `target/dev-logs` of its tree) | bounded daemon log and default journal, by store and provider | [world.rs][world] |
| `ACQ_NO_KEYRING=1` | off | logins in memory only, never plaintext on disk | [auth.rs][auth] |
| `ACQ_SHELL=<shell>` | detected | the shell the commands acq prints are quoted for: `posix`, `pwsh` (PowerShell 7.3 or newer), `powershell5` (Windows PowerShell 5.1) or `cmd` (cmd.exe); unset, PowerShell 7.3 on Windows outside Git Bash and a POSIX shell elsewhere | [answer.rs][answer] |
| `ACQ_NO_SPAWN=1` | off | never start or replace a daemon; for cron, ssh and headless shells | [client.rs][client]; keyring context: [auth.rs][auth] |
| `ACQ_IDLE_SHUTDOWN=<s>` | 3600 | idle exit, this many seconds after the last connection, job submitted or job's end, once no login is under way, no job is sending or waiting to send, no lane's wait is still to run and no send is unanswered; a rails halt or a failed queue write parks the queue on disk, and nothing waiting then holds it, nor does work waiting under a closure at the hour's cap | [start.rs][daemon] |
| `ACQ_LOGIN_WITHIN=<s>` | 300 | how long a login, `acq auth`'s or the desktop window's, waits for the browser before it fails; both wait on the daemon's flow and have no bound of their own | [start.rs][daemon] |
| `ACQ_HELLO_WITHIN=<s>` | 5 | how long a daemon has to answer the handshake, and every read request after it, before it is reported unresponsive; the one exception is a quote, which the plan bounds on its own at 5 s and notes | [client.rs][client] |
| `ACQ_STARTUP_WITHIN=<s>` | 5 | how long a daemon a command started has to bind its socket before the start is reported failed | [client.rs][client] |
| `ACQ_STOP_WITHIN=<s>` | 20 | how long a stop waits for the daemon to be gone once it has acknowledged it, `acq daemon stop`'s and a job command's when it replaces a daemon; past it `acq daemon stop` says the exit was not confirmed and exits 1 | [client.rs][client] |
| `ACQ_ANNOTATION_WAIT=<s>` | 5 | how long a write waits for another writer's lock on the annotation file before it is refused as busy, and how long a first open of that file retries its switch to write-ahead logging | [annotations.rs][annotations] |
| `ACQ_STORE_WAIT=<s>` | 5 | how long a statement on the fact store or the job queue waits for another connection's lock before it is refused as busy, and how long a first open of either file retries its switch to write-ahead logging; the annotation file is its own knob's | [lib.rs][store] |
| `ACQ_JOB_RETENTION_DAYS`, `ACQ_FAILED_JOB_RETENTION_DAYS` | 7, 30 | finished-job retention for `acq result`; invalid values keep defaults | [start.rs][daemon] |
| `ACQ_TRIPWIRE` | — | retired, and arms nothing: a send ceiling stops at the first 429 or block; a daemon started with it set says so in its log | [rails.rs][rails] |
| `ACQ_MAX_SENDS=<n>` | off | rail 5: halt after `n` real sends this lifetime, or at its first 429 or block, not persisted | [rails.rs][rails] |
| `ACQ_JOURNAL=<path>` | `<log dir>/sends.jsonl`, bounded; `0` disables | rail 4: one JSON line per send, never a token or body | [rails.rs][rails] |
| `ACQ_MOCK_DEGRADED_HEAD=1` | off | the mock answers HEAD as GGG did in a December 2023 regression; the HEAD still opens its route, and the first GET teaches its limits | [mockggg.rs][mock] |
| `ACQ_MOCK_WINDOW_DIVISOR=<n>` | 1 | the mock's rate-limit windows and restrictions divided by `n`, each at least a second, the request counts kept; for a test run that would otherwise wait them out; anything but a whole number of 1 or more stops the daemon's start | [mockggg.rs][mock] |
| `ACQ_NOW=<secs>` | the system clock | now, fixed at this many whole seconds since 1970, for every age said and every time the store stamps; a test seam, so every process of one test reads one instant; the daemon's rate limiting, deadlines and waits keep the real clock; anything but whole seconds stops the process at start | [lib.rs][store] |

[provider]: crates/acquisition-protocol/src/provider.rs
[world]: crates/acquisition-store/src/world.rs
[annotations]: crates/acquisition-store/src/annotations.rs
[store]: crates/acquisition-store/src/lib.rs
[auth]: crates/acquisition-daemon/src/auth.rs
[client]: crates/acquisition-client/src/client.rs
[daemon]: crates/acquisition-daemon/src/daemon/start.rs
[rails]: crates/acquisition-daemon/src/rails.rs
[mock]: crates/acquisition-daemon/src/mockggg.rs
[answer]: crates/acquisition-search/src/answer.rs

A knob the daemon reads takes effect when it starts: set it on the
command that starts the daemon, or stop the daemon first. The rails are
for test runs against GGG; `acq daemon status` prints their state.

## Known gaps

- **Path of Exile 2 is partial.** GGG offers no PoE2 stash tabs, so
  only characters are fetched, and the search's tables cover PoE1, so a
  PoE2 item's class and totals are undecided.
- **A character fetched with an empty body shows `0` items.** GGG
  sends the same empty arrays for a stripped character and for one that
  carries nothing; `acq store characters` counts them in its footer
  alone ("with empty bodies").
- Everything else not built yet is a GitHub issue, labelled with its
  area (`area:*`) and what would fire it (`trigger:*`); what the project
  declines until a trigger is a "Not doing" line at the foot of the
  area's `decisions/<area>.md`.

## What it does not do

It does not say what an item is worth: a price is the one you set, or
your note or tab name in a public tab in the game; a note in a private
tab is no price. You post the shop pages in your league's shop
subforum on pathofexile.com; the trade site then lists the linked
items, a private tab's and a character's too, at their prices. Leave
them in place: a moved item may lose its link. It does not touch the
game client, and there are no installers, packages or automatic
updates.

## Reporting and contributing

A security problem: `SECURITY.md`, which asks for GitHub's private
reporting. A bug: an issue on this repository, through its "Report a
bug" form, which asks for the output of `acq diagnose`: the build, the
daemon, the store's counts, the rails and the ends of the send journal
and the daemon log. It replaces your account names, your paths and
anything shaped like a token, and keeps character, league and tab
names; read it before you post. An idea or a question: a discussion on
this repository. Pull requests are closed to outside contributors for
now; `CONTRIBUTING.md` says why.

## Licence

Licensed under MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`);
contributors keep their copyright and license their work under the same
terms. The Rust tree was audited against the GPL C++ app before the
declaration: `audits/relicense-2026-10/`.
