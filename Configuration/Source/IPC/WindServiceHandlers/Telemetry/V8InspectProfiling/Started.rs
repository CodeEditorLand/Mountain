//! # LibraryMountain::IPC::WindServiceHandlers::Telemetry::V8InspectProfiling::Started::Fn: Started
//!

use std::{
	sync::{Mutex, OnceLock},
	time::Instant,
};

use serde_json::{Value, json};

/// The process-local profiling start instant.
pub(super) fn Fn() -> &'static Mutex<Option<Instant>> {
	static Store:OnceLock<Mutex<Option<Instant>>> = OnceLock::new();

	Store.get_or_init(|| Mutex::new(None))
}
