//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Shared: one process-wide Tokio runtime
//!
//! ## Contract
//!
//! - `Get()` builds one multi-thread Tokio runtime once per process behind
//!   `OnceLock` and returns the shared reference; the process-wide
//!   `Runtime::Shared()` is built while entered on it, and tests build their
//!   own proactor runtimes on the same Tokio runtime.
//!
//! ## Limits
//!
//! - Two worker threads with all Tokio drivers enabled; the runtime lives for
//!   the rest of the process. It is separate from the provider proactor's
//!   shared runtime so the extension-install slice stays independently gated
//!   behind `ReactorExtensionState`.

use std::sync::OnceLock;

/// The shared multi-thread Tokio runtime for the extension install/download
/// proactor and its tests.
pub fn Get() -> &'static tokio::runtime::Runtime {
	static SHARED:OnceLock<tokio::runtime::Runtime> = OnceLock::new();

	SHARED.get_or_init(|| {
		tokio::runtime::Builder::new_multi_thread()
			.worker_threads(2)
			.enable_all()
			.thread_name("land-reactor-extension-install")
			.build()
			.expect("shared extension install proactor runtime builds")
	})
}
