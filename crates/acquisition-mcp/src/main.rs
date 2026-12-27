//! `acq-mcp` — MCP server frontend.
//!
//! Rulings: `decisions/frontends.md`; the cross-cutting ones are `AGENTS.md`'s.
//!
//! This file is the entry and its wiring. `server.rs` holds the tool
//! table and the handler, `params.rs` every tool's arguments, `told.rs`
//! how an answer and a refusal are told, and `describe.rs` the server's
//! own index sections.
//!
//! A thin client: it consumes exactly the two frontend surfaces —
//! the daemon protocol (via `acquisition_client`) and the shared
//! store's read API — and renders them as MCP tools over stdio.
//!
//! Two structural rules distinguish it from the CLI:
//!
//! - **It never kills or replaces a daemon** (C13, `ConnectOptions::autonomous`).
//!   A contract, artifact or provider mismatch (C84) may be a human's live
//!   GGG run; the MCP reports it and stops. It lazy-spawns into an empty
//!   socket, in either mode (C88, no rule on who starts a real-mode
//!   daemon).
//! - **It never logs anyone in.** A login is a person's act, in a
//!   browser, through the CLI. Agent traffic against GGG itself is allowed (C14): humans, scripts
//!   and agents are all clients of the one daemon, and the daemon is the
//!   single gate that enforces GGG's rules.
//!
//! A refresh is tools over the semantics the CLI uses (C46):
//! `refresh_plan` (derivation), of what its `request` selects, and
//! `apply_plan` (effect); `sync_policy` and `set_sync_policy` are intent
//! no refresh reads. Which tools send is the server's
//! own instructions to say (`get_info`).
//!
//! # As built: the item search
//!
//! `search`, `describe` and `show` are adapters of `acquisition-search`,
//! as `acq search` and `acq show` are (C46, C89): what a tool returns is
//! the document the CLI's `--json` prints, and nothing here evaluates.
//!
//! - **The tool takes the request itself.** The arguments of
//!   `search` are handed whole to the one reader of a request
//!   (`Asked::read`, what `--request` reads): a request, or what an
//!   answer holds one in — a count with its route, a `next`, an offer —
//!   sent back as printed. No token: a token is a terminal's encoding
//!   of the request a `next` already holds. The one exception is
//!   `saved`, which this adapter takes out and resolves before the reader
//!   (the saved search, below): nothing else of the arguments is read
//!   here.
//! - **`scope.account` selects the store**, where a terminal's
//!   `--account` does; the request is named by the words that pick the
//!   account alone in the index (the verbs' `Account::names`), which the
//!   answer keeps as `scope.account.selector` and every request it holds
//!   repeats.
//! - **An omitted realm is the terminal's rule** (C96): resolved
//!   over a store of one realm, refused over several.
//! - **The answer's JSON whole, no text.** The result's one content
//!   block is the answer, its document serialized with its keys in the
//!   order it declares them (C115), and no structured content is sent:
//!   on the MCP the JSON is the text, with no second rendering (C53).
//! - **An offer that is a command is a request too**: a refusal's
//!   `offers`, made in the search crate (`error::Offered`).
//! - **A trade site search is a request's query** (C113):
//!   `{"trade": …}`, read and translated by the same reader, so nothing
//!   here translates; `show`'s `against` takes it as a query too.
//! - **A refusal is a result marked `isError`** holding the CLI's
//!   failure document, never a JSON-RPC error, whose `data` a host need
//!   not show the model; that is kept for a call the server could not
//!   serve. [`told::failed`] sorts the two for every tool.
//! - **The corpus is held across calls** (C98, the consumer holds the
//!   corpus and checks before every answer): `search` opens the
//!   account's store and intent per call and asks the search
//!   crate's `Holder` — the one the desktop window holds — for the corpus, which
//!   is reused while its scope is the request's and `is_current` says the
//!   basis still holds. What a call pays where it does not is the
//!   `Holder`'s to say (`Holder::corpus`), and no account of it is kept
//!   here. `show` reads one item and holds nothing.
//!
//! **Every text the server serves speaks its own words** (C143, the
//! shared words first and an adapter's way on after them): every text
//! the shared crates and the daemon make — a refusal, `describe`, an
//! answer's `why` and `hint`, a daemon's refusal — speaks the request's
//! words, and its ways on are values this server sends as its tools'
//! arguments (C143; the harness's `c143_a_text_speaks_no_frontend`,
//! which reads a protocol error's message too). A person's command (`acq auth
//! check`) is left as the person's. A document is sent as serialized, so its
//! key order stands (C115). Pinned by `tests/spoken.rs`.
//!
//! Pinned by `tests/search_tools.rs`: AQ1–AQ5 through the tools over a
//! fixture, each answer and each of the search crate's refusals held
//! equal to the CLI's document.
//!
//! # As built: pricing
//!
//! `price_status`, `price_list`, `price_show`, `shop_render`,
//! `reference_currency`, `price_set` and `price_clear` are adapters of
//! `acquisition_plan::pricing`, the functions `acq price`, `acq shop
//! render` and `acq reference currency` call (C46): a tool returns the
//! document the CLI's `--json` prints for the same request, and a
//! refusal is a result marked `isError` holding the CLI's failure
//! document, `{"error": …}` in the CLI's words (C11), this server's
//! way on after them. Pricing reads intent and facts through the store:
//! no daemon, no network (C64).
//!
//! One rule is this adapter's and stricter than the CLI's: a write that
//! names no revision is a create (C52; `pricing::Expect::Create`), so a
//! set or a clear over a row of the target's own must name the revision
//! it replaces and is otherwise refused naming the current one; the
//! CLI's default replaces whatever is stored. The shop template is the
//! page's text here, a file there. Pinned by `tests/pricing_tools.rs`.
//!
//! # As built: the saved search
//!
//! `saved_searches`, `saved_search_set` and `saved_search_clear` are
//! adapters of `acquisition_verbs::saved`, the functions `acq saved`
//! calls (C46), and `search` takes `saved`, which `acq search --saved`
//! runs: a tool returns the document the CLI's `--json` prints for the
//! same request, a refusal in a result marked `isError`. The saved
//! searches are the world's, in its user file (C167): no daemon, no
//! network, and no account but where a create resolves its realm.
//!
//! [`server::AcqMcp`]'s `saved_into` puts a saved search into `search`'s
//! arguments. What `saved_search_set` writes is said by `id` and
//! `if_revision`:
//!
//! - no `id`: a create under a minted id;
//! - `id` and `if_revision`: a write over the row at exactly that
//!   revision, the fields not named kept;
//! - `id` and no `if_revision` (or 0): a create at the id, the whole
//!   value, landing only where no live row stands (a clear's undo).
//!
//! Every other pair is the verbs' `arguments`. `account` is read only
//! where a create names no realm, to resolve it.
//!
//! The stricter rule is the pricing section's: a write that names no
//! revision is a create (C52), and no form here writes at the revision
//! read, the CLI's default. Pinned by `tests/saved_tools.rs`.

mod describe;
mod params;
mod server;
mod told;
mod transport;

use acquisition_search::Holder;
use acquisition_verbs::Frontend;
use anyhow::Result;
use rmcp::ServiceExt;

use crate::server::AcqMcp;

/// The channel every intent write from this binary is stamped with (C65).
const WRITTEN_VIA: &str = "mcp";

/// C213 — this program allocates through mimalloc, as `acq` does: it
/// holds a corpus and replaces it, and macOS's allocator keeps the large
/// blocks a replaced corpus frees where mimalloc uses them again. A
/// global allocator is a program's, and no library crate links one. It
/// reads the `MIMALLOC_*` variables of the environment.
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[tokio::main]
async fn main() -> Result<()> {
    // C88: refused before serving — the host shows the line.
    let frontend = match Frontend::agent(WRITTEN_VIA) {
        Ok(frontend) => frontend,
        Err(e) => {
            eprintln!("acq-mcp: {e}");
            std::process::exit(2);
        }
    };
    let (stdio, writer) = transport::stdio();
    // The writer is awaited however the service ends, so a reply queued
    // before it failed (a line answered before initialisation, then
    // stdin closed) still reaches stdout.
    let served: Result<()> = async {
        AcqMcp {
            frontend,
            held: Holder::new(),
        }
        .serve(stdio)
        .await?
        .waiting()
        .await?;
        Ok(())
    }
    .await;
    let _ = writer.await;
    served
}
