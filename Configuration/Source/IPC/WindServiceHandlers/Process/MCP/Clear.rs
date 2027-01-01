//! # LibraryMountain::IPC::WindServiceHandlers::Process::MCP::Clear: reset the MCP registry

/// Drops installed servers and the gallery manifest (tests).
pub fn Fn() {

	if let Ok(mut Guard) = State::Fn().lock() {
		*Guard = Registry::MCPRegistryRow::New();
	}
}

use super::{Registry, State};
