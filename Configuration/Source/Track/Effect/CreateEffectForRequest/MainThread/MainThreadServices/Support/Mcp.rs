//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Mcp: MCP helpers
//!
//! ## Contract
//!
//! - `McpDefinitionSnapshot::Fn(&ServiceState) -> Vec<Value>`: collects the
//!   stored MCP server definitions (objects carrying a `launch`) in registry
//!   order for `$onDidChangeMcpServerDefinitions`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns the helper.
//!
//! Schema index: this file declares its child and holds no definition of its
//! own.

/// Stored MCP definition snapshot.
#[path = "Mcp/McpDefinitionSnapshot.rs"]
pub mod McpDefinitionSnapshot;
