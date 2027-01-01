//! # LibraryMountain::IPC::WindServiceHandlers::Process::MCP::Registry::List: list installed servers in insertion order

impl MCPRegistryRow {

	/// Returns every installed server in insertion order.
	pub(in crate::IPC::WindServiceHandlers::Process::MCP) fn List(
		&self,
	) -> Vec<Value> {
		self.Order
			.iter()
			.filter_map(|ID| self.Installed.get(ID).cloned())
			.collect()
	}
}

use serde_json::Value;

use super::MCPRegistryRow;
