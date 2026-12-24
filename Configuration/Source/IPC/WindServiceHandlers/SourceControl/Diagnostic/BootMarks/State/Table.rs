//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Diagnostic::BootMarks::State::Table: pending request table
//!

use std::{collections::HashMap, sync::{Mutex, OnceLock}};

use super::super::Contract::Pending;

/// Returns the process-wide pending-request table, initialising it on first
/// use.
pub(in crate::IPC::WindServiceHandlers::SourceControl::Diagnostic::BootMarks) fn Fn() -> &'static Pending::Type {
	static PendingTable:OnceLock<Pending::Type> = OnceLock::new();

	PendingTable.get_or_init(|| Mutex::new(HashMap::new()))
}
