//! # LibraryMountain::IPC::WindServiceHandlers::Telemetry::TestResults::Results::Fn: Results
//!

use std::sync::{Mutex, OnceLock};

use serde_json::Value;

/// The process-local test results list.
pub(super) fn Fn() -> &'static Mutex<Vec<Value>> {
	static Store:OnceLock<Mutex<Vec<Value>>> = OnceLock::new();

	Store.get_or_init(|| Mutex::new(Vec::new()))
}
