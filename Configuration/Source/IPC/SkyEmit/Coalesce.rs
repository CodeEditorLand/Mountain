//! # LibraryMountain::IPC::SkyEmit::Coalesce: bounded, order-preserving renderer emit coalescer
//!
//! ## Contract
//!
//! - `Submit(Handle, Channel, Payload) -> Result<(), (String, Value)>`: when
//!   `Channel`/`Payload` is a coalescable renderer notification (decoration
//!   changes, diagnostics changes, configuration changes and the seven
//!   `sky://statusbar/*` mutations) the event is queued on a bounded worker and
//!   `Ok(())` means it will be emitted within `Window`; any other channel
//!   returns the event unchanged as `Err` so the caller emits it inline with no
//!   added latency.
//! - `MUST` preserve emission order: a flush emits buffered entries in arrival
//!   order, and two events merge only when the second arrives with the same
//!   merge key as the immediately preceding buffered entry.
//! - `MUST` keep the merged state equivalent to the live sequence: decoration
//!   resource lists concatenate and a `null` list supersedes them all, and
//!   diagnostics merge per-URI marker snapshots with the later snapshot
//!   winning; configuration changes union their `keys` in first-seen order.
//! - Status-bar mutations merge per item id: entry and message payloads merge
//!   field by field with the later payload winning each field it carries, a
//!   dispose payload collapses to the later payload, and the transient message
//!   channels key by message id with Sky's default `status.extensionMessage`
//!   when the payload names none. Status-bar events never merge across
//!   channels, so one id's update/dispose sequence keeps its arrival order.
//! - Every status-bar mutation targets the `main` window through `EmitInline`
//!   on both the buffered flush and the inline fallback; every other channel
//!   keeps the app-wide broadcast.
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
//! - `MaxBytes` counts each envelope's estimated payload size (a structural
//!   walk of the JSON value, not a second serialisation of the payload), not
//!   the merged payload; merging only shrinks or preserves it.
//!
//! Because: every `AppHandle::emit` serialises the payload and evals a script
//! in the webview on the main thread; a git refresh emitting thousands of
//! decoration and diagnostics updates saturated the event loop and the HTTP/2
//! Relay session behind it.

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
pub const Capacity: usize =
	Common::Generated::TransportPolicy::TAURI_COALESCE_CAPACITY;

/// Maximum delay between the first buffered event and its flush.
pub const Window: Duration = Duration::from_millis(
	Common::Generated::TransportPolicy::TAURI_COALESCE_WINDOW_MILLISECONDS,
);

/// Maximum envelopes folded into one flush pass.
pub const MaxItems: usize =
	Common::Generated::TransportPolicy::TAURI_COALESCE_MAX_ITEMS;

/// Maximum estimated payload bytes folded into one flush pass.
pub const MaxBytes: usize =
	Common::Generated::TransportPolicy::TAURI_COALESCE_MAX_BYTES;

/// Renderer channel for decoration-provider changes.
pub const DecorationsChannel: &str = SkyEvent::Wire::DecorationsChanged;

/// Renderer channel for diagnostics/marker changes.
pub const DiagnosticsChannel: &str = SkyEvent::Wire::DiagnosticsChanged;

/// Renderer channel for configuration changes.
pub const ConfigurationChannel: &str = SkyEvent::Wire::ConfigurationChanged;

/// Window that receives every status-bar mutation.
pub const MainWindow: &str = "main";

/// Renderer channel for status-bar item creation.
pub const StatusBarCreateChannel: &str = SkyEvent::Wire::StatusBarCreate;

/// Renderer channel for a full status-bar entry upsert.
pub const StatusBarSetEntryChannel: &str = SkyEvent::Wire::StatusBarSetEntry;

/// Renderer channel for a status-bar text update.
pub const StatusBarUpdateChannel: &str = SkyEvent::Wire::StatusBarUpdate;

/// Renderer channel for retiring a status-bar item.
pub const StatusBarDisposeChannel: &str = SkyEvent::Wire::StatusBarDispose;

/// Renderer channel for retiring a status-bar entry.
pub const StatusBarDisposeEntryChannel: &str =
	SkyEvent::Wire::StatusBarDisposeEntry;

/// Renderer channel for a transient status-bar message.
pub const StatusBarSetMessageChannel: &str =
	SkyEvent::Wire::StatusBarSetMessage;

/// Renderer channel for retiring a transient status-bar message.
pub const StatusBarDisposeMessageChannel: &str =
	SkyEvent::Wire::StatusBarDisposeMessage;

/// Every status-bar mutation channel in `SkyEvent` order, derived from the
/// generated `SkyEvent` wire table (no hand channel list): every generated
/// event wire under `sky://statusbar/`.
pub fn StatusBarChannels() -> &'static [&'static str] {
	static CHANNELS: OnceLock<Vec<&'static str>> = OnceLock::new();

	CHANNELS.get_or_init(|| {
		SkyEvent::Enum::All()
			.iter()
			.map(|Event| Event.Wire())
			.filter(|Wire| Wire.starts_with("sky://statusbar/"))
			.collect()
	})
}

/// Sky's default transient-message id, used when a message payload carries no
/// id (matches `InstallStatusbar.ts` `MessageID`).
pub const DefaultMessageID: &str = "status.extensionMessage";

type Emit = Arc<dyn Fn(&str, Value) + Send + Sync>;

struct Envelope {
	Emit: Emit,

	Channel: String,

	Payload: Value,

	Bytes: usize,
}

struct Pending {
	Emit: Emit,

	Channel: String,

	Key: Option<String>,

	Payload: Value,
}

static QueueSender: OnceLock<Sender<Envelope>> = OnceLock::new();

/// Whether `Channel` is one of the high-volume renderer channels the
/// coalescer buffers. Checked before any payload conversion so every other
/// channel keeps the direct one-pass emit.
pub fn Coalescable(Channel: &str) -> bool {
	Common::Generated::TransportPolicy::ResolveCoalescing(Channel).is_some()
}

/// Window a channel is delivered to, or `None` for the app-wide broadcast.
pub fn TargetOf(Channel: &str) -> Option<&'static str> {
	if StatusBarChannels().contains(&Channel) { Some(MainWindow) } else { None }
}

/// Emit one event immediately, targeting the channel's window when it has one.
///
/// The coalescer flush and the inline fallback both use this entry, so a
/// status-bar mutation targets `main` whether it was buffered or emitted
/// inline; every other channel keeps the app-wide broadcast.
///
/// # Errors
///
/// Returns the Tauri emit error text.
pub fn EmitInline<R: Runtime>(
	Handle: &AppHandle<R>,

	Channel: &str,

	Payload: Value,
) -> Result<(), String> {
	match TargetOf(Channel) {
		Some(Target) => {
			Handle
				.emit_to(Target, Channel, Payload)
				.map_err(|Error| Error.to_string())
		},

		None => {
			Handle.emit(Channel, Payload).map_err(|Error| Error.to_string())
		},
	}
}

/// Queue one coalescable renderer event. `Err((Channel, Payload))` means the
/// caller must emit the event inline (channel not coalescable, payload shape
/// not understood, or the bounded queue is full/closed).
pub fn Submit<R: Runtime>(
	Handle: &AppHandle<R>,

	Channel: &str,

	Payload: Value,
) -> Result<(), (String, Value)> {
	if MergeKey(Channel, &Payload).is_none() {
		return Err((Channel.to_string(), Payload));
	}

	let Bytes = Estimate(&Payload);

	let Handle_ = Handle.clone();

	let Emit: Emit = Arc::new(move |Channel: &str, Payload: Value| {
		// swallow-policy: justified: fire-and-forget inline IPC emit; transport
		// failure is an expected failure
		let _ = EmitInline(&Handle_, Channel, Payload);
	});

	let Envelope =
		Envelope { Emit, Channel: Channel.to_string(), Payload, Bytes };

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

		Hosted::Execution::Spawn::Tauri(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				loop {
					let Some(First) = Rx.recv().await else {
						break;
					};

					let Sleep = tokio::time::sleep(Window);

					tokio::pin!(Sleep);

					let mut Buffer: Vec<Pending> = Vec::new();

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
			},
		);

		Tx
	})
}

/// Buffer one envelope, folding it into the buffered tail when the merge key
/// matches and the payloads merge; otherwise append it in arrival order.
fn Fold(Buffer: &mut Vec<Pending>, Envelope: Envelope) {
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
		Emit: Envelope.Emit,

		Channel: Envelope.Channel,

		Key,

		Payload: Envelope.Payload,
	});
}

/// Merge identity of one event, or `None` when the channel/payload is not
/// coalescable and must be emitted inline.
fn MergeKey(Channel: &str, Payload: &Value) -> Option<String> {
	match Channel {
		DecorationsChannel => {
			Some(format!("decorations:{}", FieldKey(Payload.get("handle"))))
		},

		DiagnosticsChannel => {
			Some(format!(
				"diagnostics:{}",
				FieldKey(Payload.get("owner").or_else(|| Payload.get("Owner")))
			))
		},

		ConfigurationChannel => Some(String::from("configuration")),

		StatusBarCreateChannel
		| StatusBarSetEntryChannel
		| StatusBarUpdateChannel
		| StatusBarDisposeChannel
		| StatusBarDisposeEntryChannel => {
			Some(format!("statusbar:{}", StatusBarID(Payload)))
		},

		StatusBarSetMessageChannel | StatusBarDisposeMessageChannel => {
			Some(format!("statusbar:message:{}", MessageID(Payload)))
		},

		_ => None,
	}
}

/// Stable textual identity of a handle field.
fn FieldKey(Value: Option<&Value>) -> String {
	match Value {
		Some(Value::String(Text)) => Text.clone(),

		Some(Other) => Other.to_string(),

		None => String::from("null"),
	}
}

/// Status-bar item identity: `id` then `itemId`.
fn StatusBarID(Payload: &Value) -> String {
	FieldKey(
		Payload
			.get("id")
			.filter(|Each| !Each.is_null())
			.or_else(|| Payload.get("itemId").filter(|Each| !Each.is_null())),
	)
}

/// Transient-message identity: `id`, `itemId`, `messageID`, then Sky's default.
fn MessageID(Payload: &Value) -> String {
	let ID = Payload
		.get("id")
		.filter(|Each| !Each.is_null())
		.or_else(|| Payload.get("itemId").filter(|Each| !Each.is_null()))
		.or_else(|| Payload.get("messageID").filter(|Each| !Each.is_null()));

	match ID {
		Some(Value::String(Text)) => Text.clone(),

		Some(Other) => Other.to_string(),

		None => String::from(DefaultMessageID),
	}
}

/// Merge `Next` into `Previous` for one channel; `None` keeps both separate.
fn Merge(Channel: &str, Previous: &Value, Next: &Value) -> Option<Value> {
	match Channel {
		DecorationsChannel => MergeDecorations(Previous, Next),

		DiagnosticsChannel => MergeDiagnostics(Previous, Next),

		ConfigurationChannel => MergeConfiguration(Previous, Next),

		StatusBarCreateChannel
		| StatusBarSetEntryChannel
		| StatusBarUpdateChannel
		| StatusBarSetMessageChannel => MergeStatusBarFields(Previous, Next),

		StatusBarDisposeChannel
		| StatusBarDisposeEntryChannel
		| StatusBarDisposeMessageChannel => MergeStatusBarDispose(Previous, Next),

		_ => None,
	}
}

/// Decoration changes for one provider: resource lists concatenate (duplicate
/// refreshes are idempotent in Sky) and a `null` list supersedes them all
/// because it means "every decoration for this provider changed".
fn MergeDecorations(Previous: &Value, Next: &Value) -> Option<Value> {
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

/// Diagnostics changes for one owner: union the changed URI lists and merge
/// per-URI marker snapshots with the later snapshot winning.
fn MergeDiagnostics(Previous: &Value, Next: &Value) -> Option<Value> {
	let (Value::Object(First), Value::Object(Second)) = (Previous, Next) else {
		return None;
	};

	let mut Merged = Second.clone();

	for Key in ["URIs", "truncatedURIs"] {
		let Combined = UnionArrays(First.get(Key), Second.get(Key))?;

		Merged.insert(Key.to_string(), Combined);
	}

	Merged.insert(
		"changedURIs".to_string(),
		MergeChangedURIs(First.get("changedURIs"), Second.get("changedURIs"))?,
	);

	Some(Value::Object(Merged))
}

/// Configuration changes: union the changed key lists in first-seen order so
/// one workbench reload covers the whole burst.
fn MergeConfiguration(Previous: &Value, Next: &Value) -> Option<Value> {
	let (Value::Object(First), Value::Object(Second)) = (Previous, Next) else {
		return None;
	};

	let Keys = match (First.get("keys"), Second.get("keys")) {
		(Some(Value::Array(_)), _) | (_, Some(Value::Array(_))) => {
			UnionArrays(First.get("keys"), Second.get("keys"))?
		},

		_ => return None,
	};

	let mut Merged = Second.clone();

	Merged.insert(String::from("keys"), Keys);

	Some(Value::Object(Merged))
}

/// Status-bar entry and message payloads merge field by field: the later
/// payload wins every field it carries and earlier fields it omits stay.
fn MergeStatusBarFields(Previous: &Value, Next: &Value) -> Option<Value> {
	let (Value::Object(First), Value::Object(Second)) = (Previous, Next) else {
		return None;
	};

	let mut Merged = First.clone();

	for (Key, Value) in Second {
		Merged.insert(Key.clone(), Value.clone());
	}

	Some(Value::Object(Merged))
}

/// Dispose payloads collapse to the later payload: a dispose carries no
/// incremental state to preserve.
fn MergeStatusBarDispose(Previous: &Value, Next: &Value) -> Option<Value> {
	let (Value::Object(_), Value::Object(_)) = (Previous, Next) else {
		return None;
	};

	Some(Next.clone())
}

/// Union two arrays of scalars/URIs, preserving first-seen order.
fn UnionArrays(First: Option<&Value>, Second: Option<&Value>) -> Option<Value> {
	let mut Merged: Vec<Value> = Vec::new();

	let mut Seen = BBTreeSet::<String>::new();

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
	First: Option<&Value>,

	Second: Option<&Value>,
) -> Option<Value> {
	let mut Order: Vec<String> = Vec::new();

	let mut ByURI: BBTreeMap<String, Value> = BBTreeMap::new();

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

/// Estimated serialised payload size used for the per-flush byte budget.
///
/// Walks the JSON value structure without serialising it, so the per-event
/// budget check never pays a second serialisation before Tauri serialises the
/// merged result: strings count their UTF-8 bytes plus quotes, containers add
/// their delimiters and separators, and scalars use a fixed estimate.
fn Estimate(Payload: &Value) -> usize {
	match Payload {
		Value::Null => 4,

		Value::Bool(Value) => {
			if *Value {
				4
			} else {
				5
			}
		},

		Value::Number(_) => 8,

		Value::String(Text) => Text.len().saturating_add(2),

		Value::Array(Items) => {
			let Sum: usize = Items
				.iter()
				.map(Estimate)
				.fold(2, |Total, Each| Total.saturating_add(Each));

			Sum.saturating_add(Items.len().saturating_sub(1))
		},

		Value::Object(Entries) => {
			let Sum: usize = Entries
				.iter()
				.map(|(Key, Value)| {
					Key.len().saturating_add(3).saturating_add(Estimate(Value))
				})
				.fold(2, |Total, Each| Total.saturating_add(Each));

			Sum.saturating_add(Entries.len().saturating_sub(1))
		},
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

		assert!(MergeDecorations(&Merged, &Cleared).expect("null supersedes")["resources"].is_null());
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
	}

	#[test]
	fn ConfigurationKeysUnionInFirstSeenOrder() {
		let First =
			json!({ "keys": ["editor.fontSize", "workbench.colorTheme"] });

		let Second =
			json!({ "keys": ["workbench.colorTheme", "files.autoSave"] });

		assert_eq!(
			MergeKey(ConfigurationChannel, &First).as_deref(),
			Some("configuration")
		);

		let Merged = MergeConfiguration(&First, &Second).expect("keys merge");

		assert_eq!(
			Merged["keys"],
			json!([
				"editor.fontSize",
				"workbench.colorTheme",
				"files.autoSave"
			])
		);

		assert!(MergeConfiguration(&First, &json!({ "value": 1 })).is_none());
	}

	/// Build a pending envelope for the fold tests.
	fn EnvelopeOf(Channel: &str, Payload: Value) -> Envelope {
		let Bytes = Estimate(&Payload);

		let Emit: Emit = Arc::new(|_: &str, _: Value| {});

		Envelope { Emit, Channel: Channel.to_string(), Payload, Bytes }
	}

	#[test]
	fn StatusBarMergeKeyReadsIDOrItemID() {
		let ByID = json!({ "id": "ext.status", "text": "one" });

		let ByItemID = json!({ "itemId": "ext.status", "text": "one" });

		assert_eq!(
			MergeKey(StatusBarUpdateChannel, &ByID).as_deref(),
			Some("statusbar:ext.status")
		);

		assert_eq!(
			MergeKey(StatusBarUpdateChannel, &ByItemID).as_deref(),
			Some("statusbar:ext.status")
		);

		assert_eq!(
			MergeKey(StatusBarDisposeChannel, &json!({ "id": "ext.status" }))
				.as_deref(),
			Some("statusbar:ext.status")
		);
	}

	#[test]
	fn SetMessageKeysByDefaultIDWhenAbsent() {
		assert_eq!(
			MergeKey(StatusBarSetMessageChannel, &json!({ "text": "Saved" }))
				.as_deref(),
			Some("statusbar:message:status.extensionMessage")
		);

		assert_eq!(
			MergeKey(
				StatusBarSetMessageChannel,
				&json!({ "id": "ext.status", "text": "Saved" })
			)
			.as_deref(),
			Some("statusbar:message:ext.status")
		);

		assert_eq!(
			MergeKey(StatusBarDisposeMessageChannel, &json!({})).as_deref(),
			Some("statusbar:message:status.extensionMessage")
		);
	}

	#[test]
	fn StatusBarEntryFieldsMergeLaterWins() {
		let First = json!({
			"id": "ext.status",
			"priority": 1,
			"text": "one",
			"tooltip": "tip",
		});

		let Second = json!({
			"id": "ext.status",
			"priority": 2,
			"text": "two",
		});

		assert_eq!(
			Merge(StatusBarUpdateChannel, &First, &Second),
			Some(json!({
				"id": "ext.status",
				"priority": 2,
				"text": "two",
				"tooltip": "tip",
			}))
		);
	}

	#[test]
	fn StatusBarDisposePayloadsCollapseToLater() {
		let First = json!({ "extra": 1, "id": "ext.status" });

		let Second = json!({ "id": "ext.status" });

		assert_eq!(
			Merge(StatusBarDisposeChannel, &First, &Second),
			Some(json!({ "id": "ext.status" }))
		);
	}

	#[test]
	fn StatusBarMessageMergesFieldByField() {
		let First = json!({ "text": "Saved" });

		let Second = json!({ "hideAfter": 100, "text": "Saved again" });

		assert_eq!(
			MergeKey(StatusBarSetMessageChannel, &First),
			MergeKey(StatusBarSetMessageChannel, &Second)
		);

		assert_eq!(
			Merge(StatusBarSetMessageChannel, &First, &Second),
			Some(json!({ "hideAfter": 100, "text": "Saved again" }))
		);
	}

	#[test]
	fn StatusBarChannelsCoalesceAndTargetMain() {
		for &Channel in StatusBarChannels() {
			assert_eq!(TargetOf(Channel), Some(MainWindow));

			assert!(Coalescable(Channel));
		}

		assert_eq!(TargetOf("sky://terminal/data"), None);

		assert!(!Coalescable("sky://terminal/data"));
	}

	#[test]
	fn StatusBarChannelsNeverDeclineByShape() {
		for &Channel in StatusBarChannels() {
			for Payload in [
				json!({}),
				json!({ "id": "ext.status" }),
				json!({ "text": "Saved" }),
				Value::Null,
			] {
				assert!(MergeKey(Channel, &Payload).is_some());
			}
		}
	}

	#[test]
	fn FoldPreservesOrderForOneIDAcrossChannels() {
		let mut Buffer: Vec<Pending> = Vec::new();

		Fold(
			&mut Buffer,
			EnvelopeOf(
				StatusBarUpdateChannel,
				json!({ "id": "ext.status", "text": "one" }),
			),
		);

		Fold(
			&mut Buffer,
			EnvelopeOf(
				StatusBarUpdateChannel,
				json!({ "id": "ext.status", "text": "two" }),
			),
		);

		Fold(
			&mut Buffer,
			EnvelopeOf(
				StatusBarUpdateChannel,
				json!({ "id": "ext.other", "text": "x" }),
			),
		);

		Fold(
			&mut Buffer,
			EnvelopeOf(StatusBarDisposeChannel, json!({ "id": "ext.status" })),
		);

		assert_eq!(Buffer.len(), 3);

		assert_eq!(Buffer[0].Channel, StatusBarUpdateChannel);

		assert_eq!(
			Buffer[0].Payload,
			json!({ "id": "ext.status", "text": "two" })
		);

		assert_eq!(Buffer[1].Payload["id"], json!("ext.other"));

		assert_eq!(Buffer[2].Channel, StatusBarDisposeChannel);

		assert_eq!(Buffer[2].Payload, json!({ "id": "ext.status" }));
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
