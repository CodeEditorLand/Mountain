//! # CreateEffectForRequest::SCM::Replay: retained SCM UI commands for boot-time replay
//!
//! ## Contract
//!
//! - `Record(<SCMHandle>, <Payload>)`: appends one provider-scoped
//!   `sky://scm/command` payload to the retained log for `SCMHandle`.
//! - `Forget(<SCMHandle>)`: drops every retained command for `SCMHandle` (fresh
//!   provider registration or unregistration).
//! - `Snapshot() -> Vec<Value>`: returns every retained command in
//!   provider-handle and arrival order.
//!
//! ## Limits
//!
//! - Process-local and not persisted to disk: a new Mountain process starts
//!   empty and the extension host re-registers its SCM providers.
//! - The log keeps every provider-scoped command emitted since registration
//!   (including incremental `spliceResourceStates` updates) so replay
//!   reproduces the exact live sequence; it is cleared on unregister.

use std::{collections::BTreeMap, sync::Mutex};

use once_cell::sync::Lazy;
use serde_json::Value;

static Retained:Lazy<Mutex<BTreeMap<u32, Vec<Value>>>> =
	Lazy::new(|| Mutex::new(BTreeMap::new()));

/// Retain one provider-scoped `sky://scm/command` payload for replay.
pub fn Record(SCMHandle:u32, Payload:&Value) {
	if let Ok(mut Guard) = Retained.lock() {
		Guard.entry(SCMHandle).or_default().push(Payload.clone());
	}
}

/// Drop every retained command for provider `SCMHandle`.
pub fn Forget(SCMHandle:u32) {
	if let Ok(mut Guard) = Retained.lock() {
		Guard.remove(&SCMHandle);
	}
}

/// Snapshot every retained command, in provider-handle and arrival order.
pub fn Snapshot() -> Vec<Value> {
	match Retained.lock() {
		Ok(Guard) => Guard.values().flatten().cloned().collect(),

		Err(_) => Vec::new(),
	}
}
