//! # LibraryMountain::IPC::CommandRuntime::Test::Support: shared test runtime and temp directories
//!
//! ## Contract
//!
//! - `Run(future)` drives `future` on one process-wide, long-lived multi-thread
//!   Tokio runtime shared by every `CommandRuntime` test, so the lazy
//!   process-wide `Runtime::Handle` proactor stays alive for the whole test
//!   binary instead of dying with the first per-test runtime.
//! - `Fn(tag)` creates a fresh unique temporary directory.
//!
//! ## Limits
//!
//! - Tests using `Run` may execute concurrently on the shared runtime; each
//!   test must keep its own fixtures (temp directories are unique per call).

/// Runs `Future` on the shared long-lived Tokio runtime.
pub fn Run<F: std::future::Future>(Future: F) -> F::Output {
	Hosted::Execution::Runtime::Shared().block_on(Future)
}

/// Creates a fresh unique temporary directory tagged with `Tag`.
pub fn Fn(Tag: &str) -> std::path::PathBuf {
	TestSupport::Scratch::Unique_Dir::Fn("land-reactor-commands", Tag)
}

use std::sync::atomic::{AtomicU64, Ordering};
