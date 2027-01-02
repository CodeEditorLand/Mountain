//! # LibraryMountain::ProcessManagement::ServerManagement::Lifecycle::ServerState: running server state
//!
//! ## Contract
//!
//! - `Struct { Supervisor, PID, URL }`: running server state: the shared
//!   supervisor handle that owns the child, its last known pid and its URL.
//!
//! ## Limits
//!
//! - Plain data guarded by `SharedState::Const`; no methods. The supervisor is
//!   the single owner of the child process; this struct only mirrors the
//!   handle, pid and URL for status readers.

/// Running server state.
#[derive(Default)]
pub(crate) struct LifecycleServerState {
	pub(crate) Supervisor:
		Option<Hosted::Platform::Process::Supervisor::Runtime::Handle::Struct>,

	pub(crate) PID: Option<u32>,

	pub(crate) URL: Option<String>,
}
