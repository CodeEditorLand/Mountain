//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Shared: one process-wide Tokio runtime
//!
//! ## Contract
//!
//! - `Get()` returns the one process-wide Tokio runtime owned by
//!   `Hosted::Execution::Runtime::Shared()`; the process-wide
//!   `Runtime::Shared()` is built while entered on it, and tests build their
//!   own proactor runtimes on the same Tokio runtime.
//!
//! ## Limits
//!
//! - The runtime shape is the Hosted execution owner's shared topology (two
//!   worker threads, all Tokio drivers enabled, `land-execution` thread name);
//!   the runtime lives for the rest of the process. The extension-install slice
//!   stays independently gated behind `ReactorExtensionState` even though it
//!   shares the process-wide runtime with the provider proactor.

/// The shared multi-thread Tokio runtime for the extension install/download
/// proactor and its tests.
pub fn Get() -> &'static tokio::runtime::Runtime {

	Hosted::Execution::Runtime::Shared()
}
