//! # LibraryMountain::IPC::SkyEmit::Coalesce: bounded, order-preserving renderer emit coalescer
//!
//! ## Contract
//!
//! - `Submit(Handle, Channel, Payload) -> Result<(), (String, Value)>`: when
//!   `Channel`/`Payload` is a coalescable renderer notification (decoration
//!   changes, SCM commands, diagnostics changes) the event is queued on a
//!   bounded worker and `Ok(())` means it will be emitted within `Window`; any
//!   other channel or payload shape returns the event unchanged as `Err` so the
//!   caller emits it inline with no added latency.
//! - `MUST` preserve emission order: a flush emits buffered entries in arrival
//!   order, and two events merge only when the second arrives with the same
//!   merge key as the immediately preceding buffered entry.
//! - `MUST` keep the merged state equivalent to the live sequence: SCM
//!   `spliceResourceStates` concatenates its splice lists, `updateGroup` /
//!   `updateSourceControl` shallow-merge their partial `features` objects,
//!   decoration resource lists concatenate and a `null` list supersedes them
//!   all, and diagnostics merge per-URI marker snapshots with the later
//!   snapshot winning.
//! - `MUST` bound memory and latency: at most `Capacity` pending envelopes (a
//!   full queue returns `Err` and the caller emits inline), at most `MaxItems`
//!   envelopes and `MaxBytes` estimated payload bytes per flush pass, and a
//!   flush starts no later than `Window` after the first buffered event.
//! - Refuses a silently dropped event: `Submit` only returns `Ok` after the
//!   envelope was accepted by the bounded queue, and the worker emits every
//!   accepted entry even when its channel closes (mechanism: `try_send` error
//!   returns the envelope; the worker flushes before breaking on a closed
//!   receive).
//!
//! ## Limits
//!
//! - Only the default Tauri emit path coalesces; an installed custom
//!   `RendererTransport` keeps its own delivery semantics.
//! - Ordering is guaranteed for the buffered run; events emitted inline
//!   (non-coalescable channels or a full queue) are not interleaved with the
//!   worker's buffer.
//! - The first event of a burst is delayed by at most `Window` (8 ms); an event
//!   already accepted by the queue is not cancelled when the webview closes
//!   (the emit result is ignored, as before).
//! - `MaxBytes` counts each envelope's estimated payload size (measured by a
//!   zero-allocation counting writer, not by buffering the serialised bytes),
//!   not the merged payload; merging only shrinks or preserves it.
//!
//! Because: every `AppHandle::emit` serialises the payload and evals a script
//! in the webview on the main thread; a git refresh emitting thousands of
//! decoration and SCM updates saturated the event loop and the HTTP/2 Relay
//! session behind it.

use std::{
	sync::{Arc, OnceLock},
	time::Duration,
};

use Common::IPC::SkyEvent;
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Runtime};
use tokio::sync::mpsc::{Sender, channel, error::TrySendError};

/// Pending envelopes accepted before `Submit` refuses and the caller emits
/// inline.
pub const Capacity:usize = 4096;

/// Maximum delay between the first buffered event and its flush.
pub const Window:Duration = Duration::from_millis(8);

/// Maximum envelopes folded into one flush pass.
pub const MaxItems:usize = 4096;

/// Maximum estimated payload bytes folded into one flush pass.
pub const MaxBytes:usize = 8 * 1024 * 1024;

/// Renderer channel for decoration-provider changes.
pub const DecorationsChannel:&str = SkyEvent::Wire::DecorationsChanged;

/// Renderer channel for SCM UI mirror commands.
pub const SCMChannel:&str = SkyEvent::Wire::SCMCommand;

/// Renderer channel for diagnostics/marker changes.
pub const DiagnosticsChannel:&str = SkyEvent::Wire::DiagnosticsChanged;

type Emit = Arc<dyn Fn(&str, Value) + Send + Sync>;

struct Envelope {
	Emit:Emit,

	Channel:String,

	Payload:Value,

	Bytes:usize,
}

struct Pending {
	Emit:Emit,

	Channel:String,

	Key:Option<String>,

	Payload:Value,
}

static QueueSender:OnceLock<Sender<Envelope>> = OnceLock::new();

/// Whether `Channel` is one of the high-volume renderer channels the
/// coalescer buffers. Checked before any payload conversion so every other
/// channel keeps the direct one-pass emit.
pub fn Coalescable(Channel:&str) -> bool {
	matches!(Channel, DecorationsChannel | SCMChannel | DiagnosticsChannel)
}

/// Queue one coalescable renderer event. `Err((Channel, Payload))` means the
/// caller must emit the event inline (channel not coalescable, payload shape
/// not understood, or the bounded queue is full/closed).
pub fn Submit<R:Runtime>(
	Handle:&AppHandle<R>,

	Channel:&str,

	Payload:Value,
) -> Result<(), (String, Value)> {
	if MergeKey(Channel, &Payload).is_none() {
		return Err((Channel.to_string(), Payload));
	}

	let Bytes = Estimate(&Payload);

	let Handle_ = Handle.clone();

	let Emit:Emit = Arc::new(move |Channel:&str, Payload:Value| {
		let _ = Handle_.emit(Channel, Payload);
	});

	let Envelope =
		Envelope { Emit, Channel:Channel.to_string(), Payload, Bytes };

	match Queue().try_send(Envelope) {
		Ok(()) => Ok(()),

		Err(TrySendError::Full(Rejected))
		| Err(TrySendError::Closed(Rejected)) => {
			Err((Rejected.Channel, Rejected.Payload))
		},
	}
}

/// The process-wide worker queue, starting the flusher on first use.
fn Queue() -> &'static Sender<Envelope> {
	QueueSender.get_or_init(|| {
		let (Tx, mut Rx) = channel::<Envelope>(Capacity);

		tauri::async_runtime::spawn(async move {
			loop {
				let Some(First) = Rx.recv().await else {
					break;
				};

				let Deadline = tokio::time::Instant::now() + Window;

				let mut Buffer:Vec<Pending> = Vec::new();

				let mut Items = 1usize;

				let mut Bytes = First.Bytes;

				Fold(&mut Buffer, First);

				loop {
					while Items < MaxItems && Bytes < MaxBytes {
						match Rx.try_recv() {
							Ok(Next) => {
								Items += 1;

								Bytes += Next.Bytes;

								Fold(&mut Buffer, Next);
							},

							Err(_) => break,
						}
					}

					if Items >= MaxItems || Bytes >= MaxBytes {
						break;
					}

					let Sleep = tokio::time::sleep_until(Deadline);

					tokio::pin!(Sleep);

					tokio::select! {
						Next = Rx.recv() => {
							match Next {
								Some(Envelope) => {
									Items += 1;

									Bytes += Envelope.Bytes;

									Fold(&mut Buffer, Envelope);
								},

								None => break,
							}
						},

						_ = &mut Sleep => break,
					}
				}

				for Entry in Buffer {
					(Entry.Emit)(&Entry.Channel, Entry.Payload);
				}
			}
		});

		Tx
	})
}

/// Buffer one envelope, folding it into the buffered tail when the merge key
/// matches and the payloads merge; otherwise append it in arrival order.
fn Fold(Buffer:&mut Vec<Pending>, Envelope:Envelope) {
	let Key = MergeKey(&Envelope.Channel, &Envelope.Payload);

	if let Some(Key) = &Key {
		if let Some(Last) = Buffer.last_mut() {
			if Last.Channel == Envelope.Channel
				&& Last.Key.as_deref() == Some(Key.as_str())
			{
				if let Some(Merged) =
					Merge(&Envelope.Channel, &Last.Payload, &Envelope.Payload)
				{
					Last.Payload = Merged;

					return;
				}
			}
		}
	}

	Buffer.push(Pending {
		Emit:Envelope.Emit,

		Channel:Envelope.Channel,

		Key,

		Payload:Envelope.Payload,
	});
}

/// Merge identity of one event, or `None` when the channel/payload is not
/// coalescable and must be emitted inline.
fn MergeKey(Channel:&str, Payload:&Value) -> Option<String> {
	match Channel {
		DecorationsChannel => {
			Some(format!("decorations:{}", FieldKey(Payload.get("handle"))))
		},

		SCMChannel => {
			let Op = Payload.get("op")?.as_str()?;

			match Op {
				"spliceResourceStates" => {
					Some(format!(
						"scm:splice:{}",
						FieldKey(Payload.get("scmHandle"))
					))
				},

				"updateGroup" | "updateGroupLabel" => {
					Some(format!(
						"scm:{Op}:{}:{}",
						FieldKey(Payload.get("scmHandle")),
						FieldKey(Payload.get("groupHandle"))
					))
				},

				"updateSourceControl"
				| "setInputBoxValue"
				| "setInputBoxPlaceholder"
				| "setInputBoxEnablement"
				| "setInputBoxVisibility" => {
					Some(format!(
						"scm:{Op}:{}",
						FieldKey(
							Payload
								.get("handle")
								.or_else(|| Payload.get("scmHandle"))
						)
					))
				},

				_ => None,
			}
		},

		DiagnosticsChannel => {
			Some(format!(
				"diagnostics:{}",
				FieldKey(Payload.get("owner").or_else(|| Payload.get("Owner")))
			))
		},

		_ => None,
	}
}

/// Stable textual identity of a handle field.
fn FieldKey(Value:Option<&Value>) -> String {
	match Value {
		Some(Value::String(Text)) => Text.clone(),

		Some(Other) => Other.to_string(),

		None => String::from("null"),
	}
}

/// Merge `Next` into `Previous` for one channel; `None` keeps both separate.
fn Merge(Channel:&str, Previous:&Value, Next:&Value) -> Option<Value> {
	match Channel {
		DecorationsChannel => MergeDecorations(Previous, Next),

		SCMChannel => MergeSCMCommand(Previous, Next),

		DiagnosticsChannel => MergeDiagnostics(Previous, Next),

		_ => None,
	}
}

/// Decoration changes for one provider: resource lists concatenate (duplicate
/// refreshes are idempotent in Sky) and a `null` list supersedes them all
/// because it means "every decoration for this provider changed".
fn MergeDecorations(Previous:&Value, Next:&Value) -> Option<Value> {
	let Handle = Next.get("handle").or_else(|| Previous.get("handle"))?.clone();

	let Resources = match (Previous.get("resources"), Next.get("resources")) {
		(_, Some(Value::Null)) | (Some(Value::Null), _) => Value::Null,

		(Some(Value::Array(First)), Some(Value::Array(Second))) => {
			let mut Merged = First.clone();

			Merged.extend(Second.iter().cloned());

			Value::Array(Merged)
		},

		_ => return None,
	};

	Some(json!({ "handle": Handle, "resources": Resources }))
}

/// SCM UI mirror commands: merge only the tail run of the same operation for
/// the same provider/group; every other operation keeps its own entry.
fn MergeSCMCommand(Previous:&Value, Next:&Value) -> Option<Value> {
	let Op = Next.get("op")?.as_str()?;

	if Previous.get("op").and_then(Value::as_str) != Some(Op) {
		return None;
	}

	match Op {
		"spliceResourceStates" => {
			let NextSplices = Next.get("splices")?.as_array()?;

			let mut Merged = Previous.clone();

			let Splices = Merged.get_mut("splices")?.as_array_mut()?;

			Splices.extend(NextSplices.iter().cloned());

			Some(Merged)
		},

		"updateGroup" | "updateSourceControl" => {
			let Features =
				MergeObjects(Previous.get("features")?, Next.get("features")?)?;

			let mut Merged = Next.clone();

			Merged.as_object_mut()?.insert("features".to_string(), Features);

			Some(Merged)
		},

		"updateGroupLabel"
		| "setInputBoxValue"
		| "setInputBoxPlaceholder"
		| "setInputBoxEnablement"
		| "setInputBoxVisibility" => Some(Next.clone()),

		_ => None,
	}
}

/// Shallow-merge two partial feature objects; later keys win.
fn MergeObjects(Previous:&Value, Next:&Value) -> Option<Value> {
	let (Value::Object(First), Value::Object(Second)) = (Previous, Next) else {
		return None;
	};

	let mut Merged = First.clone();

	for (Key, Value_) in Second {
		Merged.insert(Key.clone(), Value_.clone());
	}

	Some(Value::Object(Merged))
}

/// Diagnostics changes for one owner: union the changed URI lists and merge
/// per-URI marker snapshots with the later snapshot winning.
fn MergeDiagnostics(Previous:&Value, Next:&Value) -> Option<Value> {
	let (Value::Object(First), Value::Object(Second)) = (Previous, Next) else {
		return None;
	};

	let mut Merged = Second.clone();

	for Key in ["URIs", "truncatedURIs"] {
		let Combined = UnionArrays(First.get(Key), Second.get(Key))?;

		Merged.insert(Key.to_string(), Combined);
	}

	let Changed =
		MergeChangedURIs(First.get("changedURIs"), Second.get("changedURIs"))?;

	Merged.insert("changedURIs".to_string(), Changed);

	Some(Value::Object(Merged))
}

/// Union two arrays of scalars/URIs, preserving first-seen order.
fn UnionArrays(First:Option<&Value>, Second:Option<&Value>) -> Option<Value> {
	let mut Merged:Vec<Value> = Vec::new();

	let mut Seen = std::collections::HashSet::<String>::new();

	for Source in [First, Second] {
		match Source {
			Some(Value::Array(Items)) => {
				for Item in Items {
					if Seen.insert(Item.to_string()) {
						Merged.push(Item.clone());
					}
				}
			},

			Some(Value::Null) | None => {},

			_ => return None,
		}
	}

	Some(Value::Array(Merged))
}

/// Merge `changedURIs` entries (`{ uri, markers, truncated }`) by `uri`; a
/// later entry for the same URI replaces the earlier one in place.
fn MergeChangedURIs(
	First:Option<&Value>,

	Second:Option<&Value>,
) -> Option<Value> {
	let mut Order:Vec<String> = Vec::new();

	let mut ByURI:std::collections::HashMap<String, Value> =
		std::collections::HashMap::new();

	for Source in [First, Second] {
		let Items = match Source {
			Some(Value::Array(Items)) => Items,

			Some(Value::Null) | None => continue,

			_ => return None,
		};

		for Item in Items {
			let Key = Item
				.get("uri")
				.map(|URI| URI.to_string())
				.unwrap_or_else(|| Item.to_string());

			if !ByURI.contains_key(&Key) {
				Order.push(Key.clone());
			}

			ByURI.insert(Key, Item.clone());
		}
	}

	Some(Value::Array(
		Order.into_iter().filter_map(|Key| ByURI.remove(&Key)).collect(),
	))
}

/// Zero-allocation `std::io::Write` sink that only counts serialised bytes.
struct CountingSink(usize);

impl std::io::Write for CountingSink {
	fn write(&mut self, Buffer:&[u8]) -> std::io::Result<usize> {
		self.0 = self.0.saturating_add(Buffer.len());

		Ok(Buffer.len())
	}

	fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
}

/// Estimated serialised payload size used for the per-flush byte budget.
///
/// Streams the payload into a counting sink instead of allocating a `Vec<u8>`
/// per coalescable event; the payload itself is serialised again only when
/// Tauri emits the merged result.
fn Estimate(Payload:&Value) -> usize {
	let mut Sink = CountingSink(0);

	match serde_json::to_writer(&mut Sink, Payload) {
		Ok(()) => Sink.0,

		Err(_) => 0,
	}
}

#[cfg(test)]
mod Tests {
	use super::*;

	#[test]
	fn DecorationListsConcatenateAndNullSupersedes() {
		let First = json!({ "handle": 3, "resources": ["file:///a"] });

		let Second = json!({ "handle": 3, "resources": ["file:///b"] });

		let Merged = MergeDecorations(&First, &Second).expect("lists merge");

		assert_eq!(Merged["resources"].as_array().map(Vec::len), Some(2));

		let Cleared = json!({ "handle": 3, "resources": null });

		let Refreshed =
			MergeDecorations(&Merged, &Cleared).expect("null supersedes");

		assert!(Refreshed["resources"].is_null());
	}

	#[test]
	fn ConsecutiveSCMSplicesConcatenate() {
		let First = json!({
			"op": "spliceResourceStates",
			"scmHandle": 0,
			"splices": [[0, 1]],
		});

		let Second = json!({
			"op": "spliceResourceStates",
			"scmHandle": 0,
			"splices": [[0, 0, { "resourceUri": "file:///b" }]],
		});

		assert_eq!(MergeKey(SCMChannel, &First), MergeKey(SCMChannel, &Second));

		let Merged = MergeSCMCommand(&First, &Second).expect("splices merge");

		assert_eq!(Merged["splices"].as_array().map(Vec::len), Some(2));
	}

	#[test]
	fn UpdateGroupFeaturesShallowMerge() {
		let First = json!({
			"features": { "hideWhenEmpty": false, "label": "Changes" },
			"groupHandle": 1,
			"op": "updateGroup",
			"scmHandle": 0,
		});

		let Second = json!({
			"features": { "hideWhenEmpty": true },
			"groupHandle": 1,
			"op": "updateGroup",
			"scmHandle": 0,
		});

		let Merged = MergeSCMCommand(&First, &Second).expect("features merge");

		assert_eq!(Merged["features"]["label"], json!("Changes"));

		assert_eq!(Merged["features"]["hideWhenEmpty"], json!(true));
	}

	#[test]
	fn DifferentGroupsDoNotMerge() {
		let First = json!({
			"groupHandle": 1,
			"label": "Changes",
			"op": "updateGroupLabel",
			"scmHandle": 0,
		});

		let Second = json!({
			"groupHandle": 2,
			"label": "Staged",
			"op": "updateGroupLabel",
			"scmHandle": 0,
		});

		assert_ne!(MergeKey(SCMChannel, &First), MergeKey(SCMChannel, &Second));
	}

	#[test]
	fn DiagnosticsLaterSnapshotWinsPerURI() {
		let First = json!({
			"URIs": ["file:///a", "file:///b"],
			"changedURIs": [
				{ "markers": [1], "truncated": false, "uri": "file:///a" },
				{ "markers": [2], "truncated": false, "uri": "file:///b" },
			],
			"owner": "eslint",
			"truncatedURIs": [],
		});

		let Second = json!({
			"URIs": ["file:///a"],
			"changedURIs": [
				{ "markers": [], "truncated": false, "uri": "file:///a" },
			],
			"owner": "eslint",
			"truncatedURIs": [],
		});

		let Merged =
			MergeDiagnostics(&First, &Second).expect("diagnostics merge");

		let Changed = Merged["changedURIs"].as_array().expect("array");

		assert_eq!(Changed.len(), 2);

		assert_eq!(Changed[0]["markers"], json!([]));

		assert_eq!(Changed[1]["markers"], json!([2]));

		assert_eq!(Merged["URIs"].as_array().map(Vec::len), Some(2));
	}

	#[test]
	fn NonCoalescableChannelsStayInline() {
		assert!(
			MergeKey("sky://terminal/data", &json!({ "data": "x" })).is_none()
		);

		assert!(
			MergeKey(SCMChannel, &json!({ "op": "registerGroups" })).is_none()
		);
	}
}
