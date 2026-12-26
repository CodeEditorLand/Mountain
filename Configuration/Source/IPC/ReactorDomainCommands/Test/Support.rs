//! # LibraryMountain::IPC::ReactorDomainCommands::Test::Support: shared test runtime
//!
//! ## Contract
//!
//! - `Run(future)` drives `future` on one process-wide, long-lived multi-thread
//!   Tokio runtime shared by every `ReactorDomainCommands` test, so the lazy
//!   process-wide `Runtime::Handle` proactor stays alive for the whole test
//!   binary instead of dying with the first per-test runtime.
//!
//! ## Limits
//!
//! - Tests using `Run` may execute concurrently on the shared runtime; each
//!   test must keep its own fixtures (these tests only read process state and
//!   the shared find-files cache).

/// Runs `Future` on the shared long-lived Tokio runtime.
pub fn Run<F:std::future::Future>(Future:F) -> F::Output {
	static RUNTIME:OnceLock<tokio::runtime::Runtime> = OnceLock::new();

	let Shared = RUNTIME.get_or_init(|| {
		tokio::runtime::Builder::new_multi_thread()
			.worker_threads(2)
			.enable_all()
			.build()
			.expect("build shared ReactorDomainCommands test runtime")
	});

	Shared.block_on(Future)
}

use std::sync::OnceLock;
