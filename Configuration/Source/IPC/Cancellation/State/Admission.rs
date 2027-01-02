//! # LibraryMountain::IPC::Cancellation::State::Admission: gate decision
//!
//! ## Contract
//!
//! - `Struct { CorrelationID, Token, Scope, Count, Refused }`: what the gate
//!   decided for one invoke. `Token` is the one `Hosted::Time::Scope::Scope`
//!   cancellation handle (`Hosted::Time::Scope::Scope`), not a private flag.
//!
//! ## Limits
//!
//! - Plain data: `None` fields mean nothing was registered.

/// What the gate decided for one invoke.
pub struct StateAdmission {
	/// The id that arrived on the wire, normalised (blank ids become `None`).
	pub CorrelationID: Option<String>,

	/// Polled at the dispatch task's first boundary. `None` for an
	/// uncorrelated request or when the IPC server is not yet managed.
	pub Token: Option<Cancellation>,

	/// Scope for [`super::Scoped::Fn`]; `None` when nothing was registered.
	pub Scope: Option<(String, Registry::StateRegistryType)>,

	/// The server's in-flight counter, decremented by [`super::Settle::Fn`]
	/// when the request leaves the table. `None` when nothing was registered.
	pub Count: Option<Arc<std::sync::atomic::AtomicUsize>>,

	/// True when the envelope tombstoned this id before the request arrived -
	/// the caller must not dispatch.
	pub Refused: bool,
}

use std::sync::Arc;

use Hosted::Time::Scope::Scope as Cancellation;

use super::Registry;
