//! # LibraryMountain::Environment::Language::ReactorProviders::Proactor::Shared: one process-wide Tokio runtime
//!
//! ## Contract
//!
//! - `Get()` builds one multi-thread Tokio runtime once per process behind
//!   `OnceLock` and returns the shared reference; every test and the
//!   process-wide `Runtime::Shared()` reuse it instead of creating per-test
//!   runtimes.
//!
//! ## Limits
//!
//! - Two worker threads with all Tokio drivers enabled; the runtime lives for
//!   the rest of the process.

use std::sync::OnceLock;

/// The shared multi-thread Tokio runtime for provider proactors and tests.
pub fn Get() -> &'static tokio::runtime::Runtime {

	static SHARED:OnceLock<tokio::runtime::Runtime> = OnceLock::new();

	SHARED.get_or_init(|| {
		tokio::runtime::Builder::new_multi_thread()
			.worker_threads(2)
			.enable_all()
			.thread_name("land-reactor-providers")
			.build()
			.expect("shared reactor providers runtime builds")
	})
}
