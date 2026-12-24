//! # LibraryMountain::IPC::WindServiceHandlers::Shared::LoggerRegistry::Table::Clear: reset registry
//!
//! ## Contract
//!
//! - `Fn()`: drops every registration and visibility record (tests).
//!
//! ## Limits
//!
//! - Ignores poisoned locks.

use crate::IPC::WindServiceHandlers::Shared::LoggerRegistry::Table::Registry;
use crate::IPC::WindServiceHandlers::Shared::LoggerRegistry::Table::VisibilityMap;

/// Drops every registration and visibility record (tests).
pub fn Fn() {
	if let Ok(mut Loggers) = Registry::Fn().lock() {
		Loggers.clear();
	}

	if let Ok(mut Visible) = VisibilityMap::Fn().lock() {
		Visible.clear();
	}
}
