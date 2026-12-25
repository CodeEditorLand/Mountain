//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::MCP: MCP helpers
//!
//! ## Contract
//!
//! - `MCPDefinitionSnapshot::Fn(&ServiceState) -> Vec<Value>`: collects the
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
#[path = "MCP/MCPDefinitionSnapshot.rs"]
pub mod MCPDefinitionSnapshot;
