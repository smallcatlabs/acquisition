//! The integration tests of the MCP server, one binary (C122): each
//! file under `tests/` is a module here, so the shared modules and
//! the crate's own dependencies are compiled and linked once. A file
//! that sets the process environment is its own binary instead
//! (`tools/arch-check.sh`, the layout rule), and is not listed here.

mod harness;

mod counted_tasks;
mod daemon_status;
mod ggg_door;
mod journey;
mod mcp_reference;
mod offered;
mod persisted_queue;
mod pricing_tools;
mod provider_default;
mod saved_tools;
mod search_tools;
mod spoken;
mod surface_size;
mod tool_refusals;
