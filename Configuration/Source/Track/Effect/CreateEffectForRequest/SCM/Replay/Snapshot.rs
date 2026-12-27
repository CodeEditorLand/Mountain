//! # CreateEffectForRequest::SCM::Replay::Snapshot: flattened replay payload captured by the actor
//!
//! ## Contract
//!
//! - `Commands` holds every retained provider-scoped `sky://scm/command`
//!   payload in provider-handle order and then arrival order, identical to the
//!   legacy `Snapshot` flattening.
//! - `Epoch` is the actor's monotonic clearing epoch: it advances whenever a
//!   provider log is forgotten or the actor shuts down, so callers can detect
//!   that retained state was reset between two snapshots.
//!
//! ## Limits
//!
//! - Owns cloned payloads; taking a snapshot never borrows actor state.

use serde_json::Value;

/// Immutable flattened replay payload captured at one actor epoch.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Snapshot {
	/// Actor clearing epoch at capture time.
	pub Epoch:u64,

	/// Flattened provider-scoped command payloads in replay order.
	pub Commands:Vec<Value>,
}
