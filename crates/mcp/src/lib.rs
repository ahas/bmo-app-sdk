//! The harness plugin's MCP server over a service's tool list, as the repository's `docs/mcp.md` states it.

mod failure;
mod server;

pub use failure::{ClientFault, ToolFailure};
pub use server::{About, McpTool, Server, serve};
