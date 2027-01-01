//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Query::Map: process-wide lock table

/// The process-wide lock table.
pub fn Fn() -> &'static Mutex<
	bbtree::unsync::BBTreeMap<String, ExtensionState::ContractExtensionState>,
> {
	super::super::State::Table::Static
		.get_or_init(|| Mutex::new(bbtree::unsync::BBTreeMap::new()))
}

use parking_lot::Mutex;

use super::super::Contract::ExtensionState;
