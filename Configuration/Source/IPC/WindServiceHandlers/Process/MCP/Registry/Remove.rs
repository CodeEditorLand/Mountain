//! # LibraryMountain::IPC::WindServiceHandlers::Process::MCP::Registry::Remove: remove an installed server

impl MCPRegistryRow {
	/// Removes the installed server with `ID` from the map and insertion order.
	pub(in crate::IPC::WindServiceHandlers::Process::MCP) fn Remove(
		&mut self,

		ID: &str,
	) {
		let _ = self.Installed.remove(ID);

		self.Order.retain(|Each| Each != ID);
	}
}

use super::MCPRegistryRow;
