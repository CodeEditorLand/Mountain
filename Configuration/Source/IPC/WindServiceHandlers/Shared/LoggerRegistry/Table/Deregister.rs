//! # LibraryMountain::IPC::WindServiceHandlers::Shared::LoggerRegistry::Table::Deregister: remove logger
//!
//! ## Contract
//!
//! - `Fn(Name)`: removes the logger named `Name`; unknown names are a no-op.
//!
//! ## Limits
//!
//! - In-memory only; ignores a poisoned lock.

/// Removes the logger named `Name`; unknown names are a no-op.
pub fn Fn(Name:&str) {

	if let Ok(mut Loggers) = Registry::Fn().lock() {
		let _ = Loggers.remove(Name);
	}
}

use crate::IPC::WindServiceHandlers::Shared::LoggerRegistry::Table::Registry;
