//! # LibraryMountain::IPC::ReactorCommands::Test::Support: shared test runtime and temp directories
//!
//! ## Contract
//!
//! - `Run(future)` drives `future` on one process-wide, long-lived multi-thread
//!   Tokio runtime shared by every `ReactorCommands` test, so the lazy
//!   process-wide `Runtime::Handle` proactor stays alive for the whole test
//!   binary instead of dying with the first per-test runtime.
//! - `Fn(tag)` creates a fresh unique temporary directory.
//!
//! ## Limits
//!
//! - Tests using `Run` may execute concurrently on the shared runtime; each
//!   test must keep its own fixtures (temp directories are unique per call).

/// Runs `Future` on the shared long-lived Tokio runtime.
pub fn Run<F:std::future::Future>(Future:F) -> F::Output {

	static RUNTIME:OnceLock<tokio::runtime::Runtime> = OnceLock::new();

	let Shared = RUNTIME.get_or_init(|| {
		tokio::runtime::Builder::new_multi_thread()
			.worker_threads(2)
			.enable_all()
			.build()
			.expect("build shared ReactorCommands test runtime")
	});

	Shared.block_on(Future)
}

/// Creates a fresh unique temporary directory tagged with `Tag`.
pub fn Fn(Tag:&str) -> std::path::PathBuf {

	static NEXT:AtomicU64 = AtomicU64::new(0);

	let Unique = NEXT.fetch_add(1, Ordering::Relaxed);

	let Dir = std::env::temp_dir().join(format!(
		"land-reactor-commands-{}-{}-{}",

		std::process::id(),

		Tag,

		Unique
	));

	std::fs::create_dir_all(&Dir).expect("create temp directory");

	Dir
}

use std::sync::{
	OnceLock,
	atomic::{AtomicU64, Ordering},
};
