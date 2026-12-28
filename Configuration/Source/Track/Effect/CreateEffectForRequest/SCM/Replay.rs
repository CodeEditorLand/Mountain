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
//! - `ForgetIfCurrent(<SCMHandle>)`: clears the retained log only when the
//!   provider generation observed before the call still owns the handle; a
//!   newer registration of the same handle is preserved.
//! - `Snapshot() -> Vec<Value>`: returns every retained command in
//!   provider-handle and arrival order.
//!
//! ## Opt-in actor (`ReactorSCMReplay`)
//!
//! - With the `ReactorSCMReplay` Cargo feature the retained log is owned by the
//!   single-owner `SCMReplayActor` (`Replay/Actor.rs`) behind `Handle`: typed
//!   commands/events, per-provider generations with stale rejection, bounded
//!   per-provider replay, provider table and outcome ledger, an immutable
//!   `Latest<Arc<Status>>` snapshot and `Shutdown`.
//! - Without the feature (the default) the legacy `Lazy<Mutex<BTreeMap<..>>>`
//!   below is unchanged and remains the only owner.
//! - Both paths are asynchronous at the facade: `Record`, `Forget`,
//!   `ForgetIfCurrent` and `Snapshot` are awaited by their callers.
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
//! - Under `ReactorSCMReplay` the actor additionally bounds the provider table
//!   (`Limits::MaxProviders`, least-recently-used eviction) and the recent
//!   outcome ledger (`Limits::MaxLedger`); writes to a shut-down actor are
//!   refused with a typed `Closed` outcome instead of mutating state.
//!
//! Because: the git extension emits one `spliceResourceStates` per decoration
//! burst; retaining every incremental splice grew without bound and made
//! `sky:replay-events` re-emit tens of thousands of commands on reload.

#[cfg(not(feature = "ReactorSCMReplay"))]
use std::{collections::BTreeMap, sync::Mutex};
#[cfg(feature = "ReactorSCMReplay")]
use std::sync::Arc;

use once_cell::sync::Lazy;
use serde_json::Value;

#[cfg(feature = "ReactorSCMReplay")]
#[path = "Replay/Actor.rs"]
pub mod Actor;

#[cfg(feature = "ReactorSCMReplay")]
#[path = "Replay/Command.rs"]
pub mod Command;

#[cfg(feature = "ReactorSCMReplay")]
#[path = "Replay/Event.rs"]
pub mod Event;

#[cfg(feature = "ReactorSCMReplay")]
#[path = "Replay/Handle.rs"]
pub mod Handle;

#[cfg(feature = "ReactorSCMReplay")]
#[path = "Replay/Limits.rs"]
pub mod Limits;

#[cfg(feature = "ReactorSCMReplay")]
#[path = "Replay/Outcome.rs"]
pub mod Outcome;

#[cfg(feature = "ReactorSCMReplay")]
#[path = "Replay/Snapshot.rs"]
pub mod Snapshot;

#[cfg(feature = "ReactorSCMReplay")]
#[path = "Replay/Status.rs"]
pub mod Status;

#[cfg(all(test, feature = "ReactorSCMReplay"))]
#[path = "Replay/Test.rs"]
pub mod ActorTests;

/// Maximum retained commands per provider handle.
pub(super) const MaxRetained:usize = 4096;

#[cfg(not(feature = "ReactorSCMReplay"))]
static Retained:Lazy<Mutex<BTreeMap<u32, Vec<Value>>>> =
	Lazy::new(|| Mutex::new(BTreeMap::new()));

#[cfg(feature = "ReactorSCMReplay")]
static GlobalHandle:Lazy<Handle::Handle> = Lazy::new(Handle::Handle::new);

#[cfg(feature = "ReactorSCMReplay")]
fn Global() -> &'static Handle::Handle { &GlobalHandle }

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
#[cfg(not(feature = "ReactorSCMReplay"))]
pub async fn Record(SCMHandle:u32, Payload:&Value) {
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

/// Retain one provider-scoped `sky://scm/command` payload through the actor.
#[cfg(feature = "ReactorSCMReplay")]
pub async fn Record(SCMHandle:u32, Payload:&Value) {
	match Global().Record(SCMHandle, Payload.clone()).await {
		Some(Outcome::RecordOutcome::Closed) => {
			dev_log!(
				"scm",
				"warn: [SCMReplayActor] record for handle {} refused: actor closed",
				SCMHandle
			)
		},

		None => {
			dev_log!(
				"scm",
				"warn: [SCMReplayActor] record for handle {} refused: actor unavailable",
				SCMHandle
			)
		},

		_ => {},
	}
}

/// Drop every retained command for provider `SCMHandle`.
#[cfg(not(feature = "ReactorSCMReplay"))]
pub async fn Forget(SCMHandle:u32) {
	if let Ok(mut Guard) = Retained.lock() {
		Guard.remove(&SCMHandle);
	}
}

/// Drop every retained command for provider `SCMHandle` through the actor.
#[cfg(feature = "ReactorSCMReplay")]
pub async fn Forget(SCMHandle:u32) {
	match Global().Forget(SCMHandle).await {
		Some(Outcome::ForgetOutcome::Closed) | None => {
			dev_log!(
				"scm",
				"warn: [SCMReplayActor] forget for handle {} refused: actor \
			 unavailable",
				SCMHandle
			)
		},

		_ => {},
	}
}

/// Drop the retained commands for `SCMHandle` only when its generation has
/// not changed since the call was made.
#[cfg(not(feature = "ReactorSCMReplay"))]
pub async fn ForgetIfCurrent(SCMHandle:u32) { Forget(SCMHandle).await; }

/// Drop the retained commands for `SCMHandle` only when the generation
/// observed before the call still owns the handle.
#[cfg(feature = "ReactorSCMReplay")]
pub async fn ForgetIfCurrent(SCMHandle:u32) {
	let Expected = Global().Generation(SCMHandle);

	match Global().Forget_Expected(SCMHandle, Expected).await {
		Some(Outcome::ForgetOutcome::Stale { Expected, Current }) => {
			dev_log!(
				"scm",
				"warn: [SCMReplayActor] stale forget for handle {} rejected \
				 (expected generation {}, current {})",
				SCMHandle,
				Expected,
				Current
			);
		},

		Some(Outcome::ForgetOutcome::Closed) | None => {
			dev_log!(
				"scm",
				"warn: [SCMReplayActor] forget for handle {} refused: actor \
			 unavailable",
				SCMHandle
			)
		},

		_ => {},
	}
}

/// Snapshot every retained command, in provider-handle and arrival order.
#[cfg(not(feature = "ReactorSCMReplay"))]
pub async fn Snapshot() -> Vec<Value> {
	match Retained.lock() {
		Ok(Guard) => Guard.values().flatten().cloned().collect(),

		Err(_) => Vec::new(),
	}
}

/// Snapshot every retained command through the actor, in provider-handle and
/// arrival order.
#[cfg(feature = "ReactorSCMReplay")]
pub async fn Snapshot() -> Vec<Value> {
	match Global().Snapshot().await {
		Some(Taken) => Taken.Commands,

		None => {
			dev_log!(
				"scm",
				"warn: [SCMReplayActor] snapshot unavailable; returning no \
				 retained SCM commands"
			);

			Vec::new()
		},
	}
}

/// Clear all retained state and close the actor to writes.
#[cfg(feature = "ReactorSCMReplay")]
pub async fn Shutdown() -> Option<Outcome::ShutdownOutcome> {
	Global().Shutdown().await
}

/// Latest immutable actor status snapshot.
#[cfg(feature = "ReactorSCMReplay")]
pub fn Status() -> Arc<Status::Status> { Global().Snapshot_Status() }

#[cfg(feature = "ReactorSCMReplay")]
use crate::dev_log;

#[cfg(test)]
mod Tests {
	use serde_json::json;

	use super::*;

	/// Two consecutive splices for one provider replay as one command whose
	/// `splices` array is their concatenation.
	#[tokio::test]
	async fn ConsecutiveSplicesCompactIntoOneEntry() {
		let Handle = 91_001;

		Record(
			Handle,

			&json!({ "op": "spliceResourceStates", "scmHandle": Handle, "splices": [[0, 1]] }),
		)
		.await;

		Record(
			Handle,

			&json!({ "op": "spliceResourceStates", "scmHandle": Handle, "splices": [[1, 0, { "resourceUri": "file:///a" }]] }),
		)
		.await;

		let Snapshot = Snapshot().await;

		let Splices:Vec<&Value> = Snapshot
			.iter()
			.filter(|Entry| Entry.get("scmHandle") == Some(&json!(Handle)))
			.filter(|Entry| {
				Entry.get("op") == Some(&json!("spliceResourceStates"))
			})
			.collect();

		assert_eq!(Splices.len(), 1);

		assert_eq!(Splices[0]["splices"].as_array().map(Vec::len), Some(2));

		Forget(Handle).await;
	}

	/// An intervening command keeps the following splice as its own entry so
	/// replay order is preserved.
	#[tokio::test]
	async fn InterveningCommandPreventsCompaction() {
		let Handle = 91_002;

		Record(
			Handle,

			&json!({ "op": "spliceResourceStates", "scmHandle": Handle, "splices": [[0, 0]] }),
		)
		.await;

		Record(
			Handle,

			&json!({ "groupHandle": 1, "label": "Changes", "op": "updateGroupLabel", "scmHandle": Handle }),
		)
		.await;

		Record(
			Handle,

			&json!({ "op": "spliceResourceStates", "scmHandle": Handle, "splices": [[0, 1]] }),
		)
		.await;

		let Count = Snapshot()
			.await
			.iter()
			.filter(|Entry| Entry.get("scmHandle") == Some(&json!(Handle)))
			.filter(|Entry| {
				Entry.get("op") == Some(&json!("spliceResourceStates"))
			})
			.count();

		assert_eq!(Count, 2);

		Forget(Handle).await;
	}

	/// The retained log never exceeds `MaxRetained` commands for one provider.
	#[tokio::test]
	async fn RetainedLogIsBounded() {
		let Handle = 91_003;

		for Index in 0..(MaxRetained + 128) {
			Record(
				Handle,

				&json!({ "groupHandle": Index, "label": "x", "op": "updateGroupLabel", "scmHandle": Handle }),
			)
			.await;
		}

		let Count = Snapshot()
			.await
			.iter()
			.filter(|Entry| Entry.get("scmHandle") == Some(&json!(Handle)))
			.count();

		assert_eq!(Count, MaxRetained);

		Forget(Handle).await;
	}
}
