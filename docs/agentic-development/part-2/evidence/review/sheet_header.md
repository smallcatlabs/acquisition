# Classing sheet: whom would each fault have hurt?

You are classing 100 findings from code reviews of one software
project. Read each finding and decide **who would ever meet the fault
it describes**, if it had not been fixed. Do not judge whether the
reviewer was right to raise it, or how well it is written. Do not look
anything up. Class from the text alone; if the text does not let you
tell, say so in your reason and pick the most likely class.

## The project, in five sentences

The project is a rewrite of an inventory tool for the online game
Path of Exile, run by one person with AI agents doing most of the
building. The game company (GGG) gives the tool access to a player's
stash and characters through its API, under a registration that can be
revoked if the tool sends too many requests or misbehaves; protecting
that relationship is the project's first rule. A background program
(the *daemon*) alone talks to the game company's servers; the player
uses a command line (`acq`), web pages served on their own computer, a
desktop window, or an AI agent through a tool interface (MCP). The
tool stores the player's items, prices and saved searches on their
own disk (some of it, like prices they set, exists nowhere else). It
also translates searches from the game's trade website into its own
search language and says whether the translation is exact.

## Glossary

- **acq / CLI**: the command-line program a player types into.
- **MCP / agent**: an AI assistant driving the tool on the player's behalf and reading its output.
- **daemon**: the background program that sends every request to the game company.
- **store / facts / intent / world**: what the tool keeps on disk: *facts* (items fetched from the game), *intent* (things the player set: prices, main account, saved searches; irreplaceable), a *world* (one folder of such data).
- **rate limit / choke point / gate**: the machinery that keeps requests to the game company under its limits.
- **trade site / translation**: the game's official item-trading website, whose searches the tool can read.
- **golden / fixture / pin / breaker**: test files: expected output, test input, a test that holds a behaviour, a test that checks a check fails when it should.
- **brief / ruling / registry / road / close / step**: the project's own planning documents and records.
- **gate / arch-check / docs-check**: the automated checks every change must pass.
- **hook**: a script git runs on commit or push.
- **seat / sitting**: a test session of an agent at the tool; the owner at the tool or the trade site.
- **round / fix round**: a review of the first build, or a review of the fix that answered a review.

## The classes (pick one; a second only if two are equally true)

| Class | Meaning |
|---|---|
| **GGG** | The game company: too many or wrong requests, a broken API rule, a risk to the registration. |
| **DATA** | A player's data or money: stored data lost, corrupted, mixed between accounts, or a wrong answer a player would act on with real in-game value (a wrong price, an item wrongly missed or included in a search). |
| **CONV** | A player's convenience: a confusing message, a wrong or missing instruction, a slow or awkward path, a crash with nothing lost, a cosmetic error a player sees. |
| **AGENT** | An AI agent reading the tool's output: a wrong or ambiguous machine-readable answer, a contract an agent relies on broken. (If a player and an agent would both meet it, pick the one more affected.) |
| **BUILDER** | A later developer or building agent: a test that does not test what it claims, a check that can be bypassed, a misleading code comment, a tool for building the project that misbehaves. |
| **RECORD** | Only the project's records: wording in a planning document, a ruling, a history note, a commit message, a review file. Nothing a player, agent or builder would be misled by in practice. |
| **NOBODY** | Real in principle, but the case cannot happen with the tool as built, or needs input no one would type. |

Also mark, if you can, **LIKELY** or **UNLIKELY**: would anyone actually reach this case in ordinary use?

---
