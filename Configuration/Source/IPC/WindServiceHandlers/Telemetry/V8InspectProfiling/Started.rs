//! # LibraryMountain::IPC::WindServiceHandlers::Telemetry::V8InspectProfiling::Started::Fn: Started

/// The process-local profiling start timestamp in wall-clock epoch
/// milliseconds.
pub(super) fn Fn() -> &'static Mutex<Option<u64>> {
	static Store:OnceLock<Mutex<Option<u64>>> = OnceLock::new();

	Store.get_or_init(|| Mutex::new(None))
}

use std::{
	sync::{Mutex, OnceLock},
};

use serde_json::{Value, json};
