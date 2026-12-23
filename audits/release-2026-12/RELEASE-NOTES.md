<!-- Draft of the notes for v1.0.0-alpha.2, 2026-12-23. The lines marked
[IF] hold only while the thing they name is so; a session settles each on
the tagged commit. Links name the tag and work once it is pushed. -->

_This is an alpha. It works, and it is not friendly yet: getting your
first items still takes a terminal. --@gerwaric_

Acquisition downloads your Path of Exile stash tabs and characters to
your own computer, where you can search them offline, set prices and
make the forum shop pages that list them. You sign in on GGG's own page.
It never posts for you and never touches the game.

**New: a window.** `acq-desktop` shows one league's items on your
computer: the trade site's filters on the left, your stash tabs and
characters in the middle, the item's card on the right. Type a name and
the list narrows as you type. It has Sign in, Update and Stop.

## Your first items

The window cannot yet choose what to download. Do this once in a
terminal, in the folder you unpacked (`./acq` on macOS and Linux,
`.\acq` on Windows), with your own league's name in place of `Covens`:

```sh
acq auth
acq policy set --if-revision 0 '{"version":3,"realms":{"pc":{"leagues":{"Covens":{"tabs":"all","characters":"all","max_age_seconds":3600}}}}}'
acq refresh --apply
acq-desktop
```

The second line says what to keep up to date: every stash tab and
character in that league. The third downloads the list of your tabs.
Then choose your league in the window and click **Update**. When it
stops and says more requests are planned, click it again, until nothing
is left.

If your shell objects to the quotes (Windows PowerShell 5.1 and cmd do
not pass them on), save what stands between them as `keep.json` and run
`acq policy set --if-revision 0 "@keep.json"`.

**How long it takes.** GGG lets a program read about 30 stash tabs every
five minutes for one account. Up to 30 tabs arrive in under a minute; about
340 took an hour. You can search what has arrived while the rest waits.
Afterwards an update asks only for what is older than the hour you set,
so with hundreds of tabs set a longer time (`86400` is a day).

## Path of Exile 2

Your characters only: what they wear, their jewels and their skill gems.
**No stash tabs, because GGG does not offer them to any program yet**,
and no backpack. The window's filters are Path of Exile 1's, so some
find nothing on a Path of Exile 2 item. If your stash is what you came
for, wait. Otherwise the second line above is:

```sh
acq policy set --if-revision 0 '{"version":3,"realms":{"poe2":{"leagues":{"Early Access":{"characters":"all","max_age_seconds":3600}}}}}'
```

## If you used alpha.1

- **Copy your data folder first if you might go back.** The new version
  changes the file your items are in the first time it reads it, and
  `alpha.1` cannot read it after that. Your prices and settings are
  readable by both. The folder is `~/.local/share/acq` on Linux,
  `~/Library/Application Support/com.smallcatlabs.acq` on macOS and
  `%APPDATA%\smallcatlabs\acq\data` on Windows.
- **Sign in again**, once: run `acq auth`. The sign-in `alpha.1` saved is
  not used. It stays in your system's keyring, under your account's
  name, until you delete it there.
- [IF #639 is open] **Run `acq auth` before you open the window.** Until a
  command has read your old items once, the window refuses to open.
- Your items, prices and settings carry over.
- Gone: `acq demo`, `acq store import`, `acq daemon reset-tripwire`, and the
  `ACQ_ACCOUNT` and `ACQ_TRIPWIRE` variables. `ACQ_ACCOUNT` is ignored
  without a word: with several accounts, name one with `--account`.

## Also new

- Items and characters of league 3.30 are read.
- Save a search and run it again: `acq saved`.
- Keep a copy of your history, prices and saved searches, and put it
  back: `acq store backup`, `acq store restore`.
- A renamed account keeps its history.
- Requests go to GGG one at a time for each limit. After GGG refuses
  one, that kind of request stops for a while and starts again by
  itself; there is nothing to reset.
- `acq diagnose` prints what a bug report needs, with your account name
  and folders replaced.
- For an agent: 31 tools in `acq-mcp`, up from 25, saved searches among
  them.

## Known trouble

- The window needs Chrome, Brave, Edge or Chromium to look like an app;
  without one it opens in your default browser.
- The window asks you to choose a league every time it opens, and with
  two accounts on the computer it asks you to sign in every time
  (`acq-desktop --account <name> --league <name>` avoids both).
- [IF #637 is open] "Choose a league first" stays in red after you have
  chosen one. Ignore it.
- [IF #621 is open] `acq auth logout` does nothing while Acquisition's
  background program is not running. Run `acq auth check` first.
- [IF #588 is open] If the background program stops during an update, the
  window keeps waiting. Close it and open it again.
- macOS: fetch the archive with `curl`, not a browser, or macOS refuses
  to run it. Windows: SmartScreen may ask, because the programs are not
  signed.

[Install](https://github.com/smallcatlabs/acquisition/blob/v1.0.0-alpha.2/README.md#install)
says how to check and unpack the archive for your system.
[acquisition-qt](https://github.com/smallcatlabs/acquisition-qt) keeps
working beside it, and does far more in its window today.

**Tell me where it stopped you.** Not a bug, a place you got stuck, is
the most useful report:
[Discussions](https://github.com/smallcatlabs/acquisition/discussions).
A bug: an issue, with what `acq diagnose` prints. A security problem:
privately, `SECURITY.md`.

Licensed MIT OR Apache-2.0.
