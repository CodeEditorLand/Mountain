//! # LibraryMountain::IPC::WindServiceHandlers::Shared::LoggerRegistry::Table::Registry: logger table
//!
//! ## Contract
//!
//! - `Fn() -> &'static Mutex<BBTreeMap<String, Value>>`: process-wide registered
//!   loggers keyed by logger name.
//!
//! ## Limits
//!
//! - Initialized once; private to `LoggerRegistry`.

/// Process-wide registered loggers keyed by logger name.
pub(in crate::IPC::WindServiceHandlers::Shared::LoggerRegistry) fn Fn()

-> &'static Mutex<BBTreeMap<String, Value>> {

	static Loggers:OnceLock<Mutex<BBTreeMap<String, Value>>> = OnceLock::new();

	Loggers.get_or_init(|| Mutex::new(BBTreeMap::new()))
}

use std::sync::{Mutex, OnceLock};

use serde_json::Value;

use bbtree::unsync::BBTreeMap;
