//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Diagnostic::BootMarks::State::Table: pending request table

/// Returns the process-wide pending-request table, initialising it on first
/// use.
pub(in crate::IPC::WindServiceHandlers::SourceControl::Diagnostic::BootMarks) fn Fn()
-> &'static Pending::ContractPendingType {
	static PendingTable: OnceLock<Pending::ContractPendingType> =
		OnceLock::new();

	PendingTable.get_or_init(|| Mutex::new(BBTreeMap::new()))
}

use std::sync::{Mutex, OnceLock};

use bbtree::unsync::BBTreeMap;

use super::super::Contract::Pending;
