//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Query::Map: process-wide lock table
//!

/// The process-wide lock table.
pub fn Fn() -> &'static Mutex<HashMap<String, ExtensionState::Struct>> {
	super::super::State::Table::Static.get_or_init(|| Mutex::new(HashMap::new()))
}

use std::collections::HashMap;

use parking_lot::Mutex;

use super::super::Contract::ExtensionState;
