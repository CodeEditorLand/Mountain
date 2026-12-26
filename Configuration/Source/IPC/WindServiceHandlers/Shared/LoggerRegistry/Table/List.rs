//! # LibraryMountain::IPC::WindServiceHandlers::Shared::LoggerRegistry::Table::List: list loggers
//!
//! ## Contract
//!
//! - `Fn() -> Vec<Value>`: returns every registered resource, sorted by logger
//!   name.
//!
//! ## Limits
//!
//! - Returns an empty vector on a poisoned lock.

/// Returns every registered resource, sorted by logger name.
pub fn Fn() -> Vec<Value> {

	Registry::Fn()
		.lock()
		.map(|Loggers| Loggers.values().cloned().collect())
		.unwrap_or_default()
}

use serde_json::Value;

use crate::IPC::WindServiceHandlers::Shared::LoggerRegistry::Table::Registry;
