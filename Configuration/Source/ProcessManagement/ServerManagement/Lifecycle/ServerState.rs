//! # LibraryMountain::ProcessManagement::ServerManagement::Lifecycle::ServerState: running server state
//!
//! ## Contract
//!
//! - `Struct { Child, Pid, URL }`: running server state: the spawned child, its
//!   pid and its URL.
//!
//! ## Limits
//!
//! - Plain data guarded by `SharedState::Const`; no methods.

/// Running server state.
#[derive(Default)]
pub(super) struct Struct {
	pub(super) Child:Option<tokio::process::Child>,

	pub(super) Pid:Option<u32>,

	pub(super) URL:Option<String>,
}
