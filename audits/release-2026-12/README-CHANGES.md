# The README's changes for alpha.2

Drafted 2026-12-23 against `origin/main` at 926c75fcf. Kept apart from
the README because the build queue is editing it (#582 takes the four
`acq web` passages out, and those edits are not repeated here). Each is
one replacement; the commit that moves the version makes them.

**1. The opening.** "It runs on macOS, Linux and Windows, for Path of
Exile 1; Path of Exile 2 follows at its launch." becomes:

> It runs on macOS, Linux and Windows. For Path of Exile 1 it reads
> stash tabs and characters; for Path of Exile 2 characters only, since
> GGG offers no Path of Exile 2 stash tabs to any program yet.

**2. Install.** The sentence "The `alpha.1` archives named below hold …
arrive with `alpha.2`." is deleted. `alpha.1` becomes `alpha.2` in the
table, the shell lines and the PowerShell lines:
`grep -c 'alpha\.1' README.md` must print 0 before section 3 is added.

**3. A new section after "Install".**

> ## Updating from alpha.1
>
> Unpack the new archive in place of the old one. Your items, prices
> and sync policy carry over. Three things to know first:
>
> - **There is no way back for the items.** The first command that reads
>   your items changes their file to the new format, and `alpha.1` then
>   refuses it ("facts file uses schema v11, newer than this build's
>   v8"). Copy the data folder first (its place is under "Before the
>   first command") if you might return. Prices and the policy are read
>   by both.
> - **Sign in again**, with `acq auth`. The login `alpha.1` saved is not
>   read. It stays in the keyring under your account's name until you
>   delete it there.
> - **Do that before you open the window.** `acq-desktop` refuses items
>   still in the old format; any `acq` command that reads the store, or a
>   login, changes them. (Only while #639 is open.)
>
> `ACQ_ACCOUNT` is no longer read: `--account` names an account each
> time.

**4. "The window".** The paragraph that begins "The list redraws by
itself" ends by sending the reader to "the terminal first". Put this at
the head of the section instead, and cut that sentence to a pointer:

> The window cannot choose what to download yet. Once, in a terminal,
> with your league's name:
>
> ```sh
> acq auth
> acq policy set --if-revision 0 '{"version":3,"realms":{"pc":{"leagues":{"Covens":{"tabs":"all","characters":"all","max_age_seconds":3600}}}}}'
> acq refresh --apply   # the list of your tabs; Update in the window brings the items, a click at a time
> acq-desktop
> ```

`readme_tour.rs` reads the README's command lines, so the build says
whether that block needs its marker.

**5. Known gaps, Path of Exile 2.** The entry gains: "A character comes
without its inventory, and the window draws Path of Exile 1's filters
in a Path of Exile 2 league."
