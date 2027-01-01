//! # LibraryMountain::IPC::WindServiceHandlers::Process::MCP::State: process-wide MCP registry

/// The process-wide MCP registry.
pub(super) fn Fn() -> &'static Mutex<Registry::MCPRegistryRow> {
	static Registry: OnceLock<Mutex<Registry::MCPRegistryRow>> =
		OnceLock::new();

	Registry.get_or_init(|| Mutex::new(Registry::MCPRegistryRow::New()))
}

use std::sync::{Mutex, OnceLock};

use super::Registry;
