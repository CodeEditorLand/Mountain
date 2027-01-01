//! # LibraryMountain::Environment::Language::ReactorProviders::Proactor::Shared: one process-wide Tokio runtime
//!
//! ## Contract
//!
//! - `Get()` returns the one process-wide Tokio runtime owned by
//!   `Hosted::Execution::Runtime::Shared()`; every test and the process-wide
//!   `Runtime::Shared()` reuse it instead of creating per-test runtimes.
//!
//! ## Limits
//!
//! - The runtime shape is the Hosted execution owner's shared topology (two
//!   worker threads, all Tokio drivers enabled, `land-execution` thread name);
//!   the runtime lives for the rest of the process.

/// The shared multi-thread Tokio runtime for provider proactors and tests.
pub fn Get() -> &'static tokio::runtime::Runtime {

	Hosted::Execution::Runtime::Shared()
}
