//! # CreateEffectForRequest::SCM::Replay: retained SCM UI commands for boot-time replay
//!
//! ## Contract
//!
//! - `Record(<SCMHandle>, <Payload>)`: appends one provider-scoped
//!   `sky://scm/command` payload to the retained log for `SCMHandle`.
//! - `MUST` compact a `spliceResourceStates` command into the immediately
//!   preceding `spliceResourceStates` command for the same provider: splices
//!   are applied in array order, so concatenating their `splices` arrays is
//!   exactly the sequence the renderer would have received live.
//! - `MUST` keep the retained log bounded: at most `MaxRetained` commands per
//!   provider; the oldest commands are dropped when the ceiling is reached.
//! - `Forget(<SCMHandle>)`: drops every retained command for `SCMHandle` (fresh
//!   provider registration or unregistration).
//! - `Snapshot() -> Vec<Value>`: returns every retained command in
//!   provider-handle and arrival order.
//!
//! ## Limits
//!
//! - Process-local and not persisted to disk: a new Mountain process starts
//!   empty and the extension host re-registers its SCM providers.
//! - Compaction is tail-only: a splice separated from the previous splice by
//!   another command is kept as its own entry so ordering is never changed.
//! - Once a provider exceeds `MaxRetained` commands the oldest entries are
//!   evicted, so replay is a bounded best-effort reconstruction; the live
//!   provider state in Mountain remains authoritative.
//!
//! Because: the git extension emits one `spliceResourceStates` per decoration
//! burst; retaining every incremental splice grew without bound and made
//! `sky:replay-events` re-emit tens of thousands of commands on reload.

use std::{collections::BTreeMap, sync::Mutex};

use once_cell::sync::Lazy;
use serde_json::Value;

/// Maximum retained commands per provider handle.
const MaxRetained:usize = 4096;

static Retained:Lazy<Mutex<BTreeMap<u32, Vec<Value>>>> =
	Lazy::new(|| Mutex::new(BTreeMap::new()));

fn IsSplice(Payload:&Value) -> bool {
	Payload.get("op").and_then(Value::as_str) == Some("spliceResourceStates")
}

/// Append `Next`'s splices to `Previous`'s in place; returns `false` when
/// either payload does not carry a `splices` array (the caller then keeps
/// `Next` as a separate entry).
fn MergeSplice(Previous:&mut Value, Next:&Value) -> bool {
	let PreviousSplices =
		match Previous.get_mut("splices").and_then(Value::as_array_mut) {
			Some(Splices) => Splices,

			None => return false,
		};

	let NextSplices = match Next.get("splices").and_then(Value::as_array) {
		Some(Splices) => Splices,

		None => return false,
	};

	PreviousSplices.extend(NextSplices.iter().cloned());

	true
}

/// Retain one provider-scoped `sky://scm/command` payload for replay.
pub fn Record(SCMHandle:u32, Payload:&Value) {
	let Ok(mut Guard) = Retained.lock() else {
		return;
	};

	let Commands = Guard.entry(SCMHandle).or_default();

	if IsSplice(Payload) {
		if let Some(Last) = Commands.last_mut() {
			if IsSplice(Last) && MergeSplice(Last, Payload) {
				return;
			}
		}
	}

	Commands.push(Payload.clone());

	if Commands.len() > MaxRetained {
		let Excess = Commands.len() - MaxRetained;

		Commands.drain(..Excess);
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

#[cfg(test)]
mod Tests {
	use serde_json::json;

	use super::*;

	/// Two consecutive splices for one provider replay as one command whose
	/// `splices` array is their concatenation.
	#[test]
	fn ConsecutiveSplicesCompactIntoOneEntry() {
		let Handle = 91_001;

		Record(
			Handle,
			&json!({ "op": "spliceResourceStates", "scmHandle": Handle, "splices": [[0, 1]] }),
		);

		Record(
			Handle,
			&json!({ "op": "spliceResourceStates", "scmHandle": Handle, "splices": [[1, 0, { "resourceUri": "file:///a" }]] }),
		);

		let Snapshot = Snapshot();

		let Splices:Vec<&Value> = Snapshot
			.iter()
			.filter(|Entry| Entry.get("scmHandle") == Some(&json!(Handle)))
			.filter(|Entry| {
				Entry.get("op") == Some(&json!("spliceResourceStates"))
			})
			.collect();

		assert_eq!(Splices.len(), 1);

		assert_eq!(Splices[0]["splices"].as_array().map(Vec::len), Some(2));

		Forget(Handle);
	}

	/// An intervening command keeps the following splice as its own entry so
	/// replay order is preserved.
	#[test]
	fn InterveningCommandPreventsCompaction() {
		let Handle = 91_002;

		Record(
			Handle,
			&json!({ "op": "spliceResourceStates", "scmHandle": Handle, "splices": [[0, 0]] }),
		);

		Record(
			Handle,
			&json!({ "op": "updateGroupLabel", "scmHandle": Handle, "groupHandle": 1, "label": "Changes" }),
		);

		Record(
			Handle,
			&json!({ "op": "spliceResourceStates", "scmHandle": Handle, "splices": [[0, 1]] }),
		);

		let Count = Snapshot()
			.iter()
			.filter(|Entry| Entry.get("scmHandle") == Some(&json!(Handle)))
			.filter(|Entry| {
				Entry.get("op") == Some(&json!("spliceResourceStates"))
			})
			.count();

		assert_eq!(Count, 2);

		Forget(Handle);
	}

	/// The retained log never exceeds `MaxRetained` commands for one provider.
	#[test]
	fn RetainedLogIsBounded() {
		let Handle = 91_003;

		for Index in 0..(MaxRetained + 128) {
			Record(
				Handle,
				&json!({ "op": "updateGroupLabel", "scmHandle": Handle, "groupHandle": Index, "label": "x" }),
			);
		}

		let Count = Snapshot()
			.iter()
			.filter(|Entry| Entry.get("scmHandle") == Some(&json!(Handle)))
			.count();

		assert_eq!(Count, MaxRetained);

		Forget(Handle);
	}
}
