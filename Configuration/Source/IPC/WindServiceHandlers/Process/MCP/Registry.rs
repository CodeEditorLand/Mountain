//! # LibraryMountain::IPC::WindServiceHandlers::Process::MCP::Registry: in-memory MCP registry

#[path = "Registry/New.rs"]
mod New;

#[path = "Registry/List.rs"]
mod List;

#[path = "Registry/Remove.rs"]
mod Remove;

/// In-memory MCP registry: installed servers plus the gallery manifest.
pub(super) struct MCPRegistryRow {
	pub(super) Installed: BBTreeMap<String, Value>,

	/// Installed server ids in insertion order (lists `Installed`).
	pub(super) Order: Vec<String>,

	pub(super) Manifest: Option<Value>,
}

use bbtree::unsync::BBTreeMap;
use serde_json::Value;
