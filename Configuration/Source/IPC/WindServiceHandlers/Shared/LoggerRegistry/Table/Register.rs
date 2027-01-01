//! # LibraryMountain::IPC::WindServiceHandlers::Shared::LoggerRegistry::Table::Register: store logger
//!
//! ## Contract
//!
//! - `Fn(Name, Resource)`: stores `Resource` under `Name`, replacing an
//!   existing entry.
//!
//! ## Limits
//!
//! - In-memory only; ignores a poisoned lock.

/// Stores `Resource` under `Name`, replacing an existing entry.
pub fn Fn(Name: String, Resource: Value) {
	if let Ok(mut Loggers) = Registry::Fn().lock() {
		let _ = Loggers.insert(Name, Resource);
	}
}

use serde_json::Value;

use crate::IPC::WindServiceHandlers::Shared::LoggerRegistry::Table::Registry;
