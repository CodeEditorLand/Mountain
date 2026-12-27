//! # LibraryMountain::ProcessManagement::ServerManagement::Lifecycle::ServerState: running server state
//!
//! ## Contract
//!
//! - `Struct { Child, PID, URL }`: running server state: the spawned child, its
//!   pid and its URL.
//!
//! ## Limits
//!
//! - Plain data guarded by `SharedState::Const`; no methods.

/// Running server state.
#[derive(Default)]
pub(crate) struct Struct {
	pub(crate) Child:Option<tokio::process::Child>,

	pub(crate) PID:Option<u32>,

	pub(crate) URL:Option<String>,
}
