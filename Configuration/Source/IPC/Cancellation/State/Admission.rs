//! # LibraryMountain::IPC::Cancellation::State::Admission: gate decision
//!
//! ## Contract
//!
//! - `Struct { CorrelationID, Token, Scope, Count, Refused }`: what the gate
//!   decided for one invoke.
//!
//! ## Limits
//!
//! - Plain data: `None` fields mean nothing was registered.

use std::sync::{
	Arc,
	atomic::AtomicBool,
};

use super::Registry;

/// What the gate decided for one invoke.
pub struct Struct {
	/// The id that arrived on the wire, normalised (blank ids become `None`).
	pub CorrelationID:Option<String>,

	/// Polled at the dispatch task's first boundary. `None` for an
	/// uncorrelated request or when the IPC server is not yet managed.
	pub Token:Option<Arc<AtomicBool>>,

	/// Scope for [`super::Scoped::Fn`]; `None` when nothing was registered.
	pub Scope:Option<(String, Registry::Type)>,

	/// The server's in-flight counter, decremented by [`super::Settle::Fn`]
	/// when the request leaves the table. `None` when nothing was registered.
	pub Count:Option<Arc<std::sync::atomic::AtomicUsize>>,

	/// True when the envelope tombstoned this id before the request arrived -
	/// the caller must not dispatch.
	pub Refused:bool,
}
