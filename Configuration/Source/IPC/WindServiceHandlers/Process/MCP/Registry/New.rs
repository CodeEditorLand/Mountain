//! # LibraryMountain::IPC::WindServiceHandlers::Process::MCP::Registry::New: construct the MCP registry
//!

impl Struct {
	/// Creates an empty MCP registry.
	pub(in crate::IPC::WindServiceHandlers::Process::MCP) fn New() -> Self {
		Self { Installed:BBTreeMap::new(), Order:Vec::new(), Manifest:None }
	}
}

use bbtree::unsync::BBTreeMap;

use super::Struct;
