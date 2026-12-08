# Classing sheet: who gains from each unit of work?

You are classing 40 units of work from one software project: a rewrite of an inventory tool for the online game Path of Exile, run by one person with AI agents doing most of the building. A player uses it through a command line (`acq`), web pages served on their own computer, a desktop window, or an AI agent through a tool interface (MCP). A background program (the daemon) alone talks to the game company's servers.

Each row of `blind-sample.tsv` gives a unit's name, its date and the text that closed it (the project's own summary of what was done; it is written in the project's compressed style). Class each from the text alone. Do not look anything up.

Classes: **WIN** a person at the pages or window; **CLI** a person at the
command line; **AGT** an agent using the tool's agent interface; **ANY**
behaviour shared by every interface (the search, the data, refusals);
**SAFE** the account's standing with the game company or the player's
data, which nobody sees; **NONE** nobody outside the project. I added
ANY: much of the search work reaches the command line, the agent
interface and the pages at once, and forcing it into one would distort
the others. `meets` is Y (changes what a person or agent meets), D
(documentation a player reads), P (a prototype or branch not in the
product), N, or mixed.

For each unit give: `your_class` (one of WIN, CLI, AGT, ANY, SAFE, NONE), `your_meets` (Y, D, P, N or mixed), and `your_reason` (one short line). If the text does not let you tell, say so in the reason and pick the most likely class.
