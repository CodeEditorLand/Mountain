//! # LibraryMountain::Environment::StorageProvider: `Storage::Provider::Trait` over JSON memento files
//!
//! ## Contract
//!
//! - `GetStorageValue(<IsGlobal>, <Key>) -> Result<Option<Value>,
//!   Error_Common::Enum>`: reads the in-memory memento map and opens an
//!   encrypted envelope when present; an empty key returns `Ok(None)` and a
//!   key over 1024 bytes returns `InvalidArgument`.
//! - `UpdateStorageValue(<IsGlobal>, <Key>, <Value>) -> Result<(),
//!   Error_Common::Enum>`: validates the key (non-empty, at most 1024 bytes)
//!   and the encoded value (at most 10 MB), updates the map, queues a debounced
//!   write, and emits `sky://storage/changed` with `{ scope, key, deleted,
//!   value }`; `value` is the unsealed value for an update and `null` for a
//!   delete. A non-deleted global-scope update also sends the ext host
//!   `ExtHostStorage$acceptValue` (`{ shared: true, key, value }`, `value`
//!   being the raw JSON text of the changed value) so `onDidChangeStorage`
//!   fires for the extension memento whose id is `key`.
//! - `GetAllStorage(<IsGlobal>) -> Result<Value, Error_Common::Enum>` /
//!   `SetAllStorage(<IsGlobal>, <State>) -> Result<(), Error_Common::Enum>`:
//!   read or replace the whole map (opening sealed/compressed/expiring values
//!   on read and sealing/compressing values on write); `SetAllStorage` queues
//!   a debounced write and
//!   emits `sky://storage/changed` with `key: null, deleted: false, value:
//!   null`.
//! - `GetStorageKeys(<IsGlobal>)` / `GetStorageEntries(<IsGlobal>)` enumerate
//!   the unsealed keys/entries of one scope from `GetAllStorage`; entries whose
//!   sealed value cannot be opened are omitted consistently with
//!   `GetAllStorage`.
//! - `OnDidChangeStorage(<ListenerHandle>)` records the listener through
//!   `SubscriptionProvider` under `storage.onDidChangeStorage`; writes continue
//!   to fan out through `sky://storage/changed`.
//! - `FlushPendingWrites(<GlobalPath>, <WorkspacePath>, <GlobalData>,
//!   <WorkspaceData>)`: writes each supplied non-empty map to disk immediately.
//! - `MUST` enforce a 64 MB encoded-size quota per scope on
//!   `UpdateStorageValue` and `SetAllStorage`, refusing a write that would
//!   exceed it with `InvalidArgument`.
//! - `MUST` seal values for sensitive keys (keys containing `secret`,
//!   `password`, `passwd`, `token`, `credential`, `api_key`, `apikey`,
//!   `api-key`, `private_key`, `privatekey`, `access_key`, `accesskey` or
//!   `authorization`, case-insensitively) into a `{ "$land.encrypted":
//!   <base64> }` envelope using the machine-derived AES-256-GCM key, and
//!   open the envelope on read; non-sensitive values stay plain JSON.
//! - `MUST` persist atomically: write `<path>.tmp`, then rename it over the
//!   target (mechanism: `SaveStorageToDisk`).
//! - `MUST` coalesce rapid writes per scope through a 100 ms debouncer whose
//!   timer snapshots the map when it fires (mechanism:
//!   `StorageWriteDebouncer`).
//! - `MUST` enforce an 8 MB encoded-size quota per extension owner in
//!   addition to the 64 MB scope quota. The owner of a key is the segment
//!   before the first `:` or `/` (`publisher.extension:key` or
//!   `publisher.extension/key`); keys without a separator belong to
//!   `default`.
//! - `MUST` compress stored values whose encoded JSON is at least 4 KB into a
//!   `{ "$land.compressed": <base64 gzip>, "$land.compressionVersion": 1 }`
//!   envelope when gzip actually shrinks the value, and transparently
//!   decompress on read.
//! - `MUST` persist a `$land.schemaVersion` marker (current version `2`) and
//!   migrate older maps on read: version 0/1 maps gain the marker and large
//!   plain values are compressed. `$land.*` keys are reserved metadata and
//!   are hidden from every public read.
//! - `MUST` support per-key TTL: a value with an expiry is stored as
//!   `{ "$land.value": <stored>, "$land.expiresAt": <unix ms> }`; reads return
//!   `Ok(None)` (and lazily drop the key) once expired.
//! - `MUST` support binary values through `SetStorageBinary` /
//!   `GetStorageBinary`; binary is stored as a base64 JSON string so the
//!   ordinary sealing, compression, TTL and quota paths apply.
//! - `MUST` apply `ApplyStorageTransaction` atomically: all operations are
//!   validated and staged before the live map is replaced, so a failure leaves
//!   the previous map untouched (rollback = no mutation).
//! - `MUST` record extension sync keys through `RegisterStorageKeysToSync`
//!   and exchange `{ schemaVersion, entries, updatedAt }` payloads through
//!   `GetStorageSyncPayload` / `ApplyStorageSyncPayload`.
//! - `MUST` flush both debouncers from `FlushAllPendingWrites`; the shutdown
//!   save path calls it before persisting the global memento.
//! - Refuses invalid keys/values with `InvalidArgument` (mechanism: `Result`);
//!   persistence and emit failures are logged and never propagated.
//!
//! ## Limits
//!
//! - Persistence is best-effort: `SaveStorageToDisk` logs and returns on
//!   serialisation, directory, write or rename failure; no retry is attempted.
//! - `FlushPendingWrites` first flushes the debouncers' pending slots and then
//!   writes the maps passed to it; it does not clear the supplied maps.
//! - A shutdown that does not call `FlushAllPendingWrites` (or the
//!   `FlushPendingWrites` path) can still lose the last debounce window.
//! - `SetAllStorage` validates keys (non-empty, at most 1024 bytes), values
//!   (at most 10 MB each) and the scope/extension quotas; a non-object
//!   `FullState` returns the serde error. Reserved `$land.*` keys in
//!   `FullState` are dropped.
//! - Encryption is best-effort at rest: when the machine key cannot be
//!   derived the sensitive value is stored as plain JSON and a warning is
//!   logged. A sealed value that fails to open is omitted (read returns
//!   `Ok(None)`, `GetAllStorage` skips the key) rather than leaking ciphertext.
//! - Sealed values are bound to the machine-derived key; a changed machine id
//!   makes previously sealed values unreadable (omitted as above).
//! - Quota accounting scans the whole scope map and measures encoded JSON
//!   sizes (including sealed and compressed envelopes); key bytes are
//!   included. Per-extension accounting derives the owner from the key prefix,
//!   so a key without `:` or `/` counts against `default`.
//! - Direct readers of `MementoGlobalStorage` / `MementoWorkSpaceStorage`
//!   (outside this provider) see the sealed/compressed envelopes for
//!   sensitive/large keys and the reserved `$land.*` metadata.
//! - `OnDidChangeStorage` records its listener handle in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only and delivers
//!   nothing; storage writes fan out through `sky://storage/changed`.
//! - Air sync has no transport in Mountain: `RegisterStorageKeysToSync` and
//!   the payload methods are real local state, but nothing pushes or pulls
//!   those payloads to/from an Air service.
//! - A transaction with many operations still seals/compresses each value
//!   before staging; the rollback is "no mutation", not an undo log.
//! - Compression is gzip of the JSON form and only when it shrinks the value;
//!   the envelope is itself plain JSON and adds overhead for small values.
//! - TTL is checked on read (lazy expiry); there is no background sweeper, so
//!   an expired key stays on disk until it is next read, enumerated, migrated
//!   or replaced.
//! - `$land.*` is reserved: callers cannot read or write those keys through
//!   this provider.

use std::{
	collections::{HashMap, HashSet},
	io::{Read, Write},
	path::PathBuf,
	sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicBool, AtomicU64, Ordering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use bbtree::BBTreeMap;
use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Storage,
	Storage::Provider::Trait as _,
};
use async_trait::async_trait;
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use serde_json::{Value, json};
use tauri::Emitter;
use tokio::fs;

use super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;

/// Counts the bytes `serde_json` writes without allocating a string, for the
/// per-value size check on storage writes.
struct CountingWriter(usize);

impl std::io::Write for CountingWriter {
	fn write(&mut self, Buffer:&[u8]) -> std::io::Result<usize> {
		self.0 += Buffer.len();

		Ok(Buffer.len())
	}

	fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
}

/// Maximum key length in bytes.
const MaximumKeyBytes:usize = 1024;

/// Maximum encoded value size in bytes (10 MB).
const MaximumValueBytes:usize = 10 * 1024 * 1024;

/// Maximum encoded size of one scope's whole memento map in bytes (64 MB).
const MaximumScopeBytes:usize = 64 * 1024 * 1024;

/// Maximum encoded size owned by one extension inside a scope (8 MB).
const MaximumExtensionBytes:usize = 8 * 1024 * 1024;

/// Values whose encoded JSON is at least this size are compressed on write.
const CompressionThresholdBytes:usize = 4 * 1024;

/// Current on-disk schema version. Version 1 was the plain map without a
/// version marker; version 2 adds the marker and compressed large values.
const CurrentSchemaVersion:u64 = 2;

/// Prefix reserved for provider metadata (`$land.*`).
const ReservedPrefix:&str = "$land.";

/// Persisted schema-version marker key.
const SchemaVersionField:&str = "$land.schemaVersion";

/// Field name of the compressed-value envelope.
const CompressedEnvelopeField:&str = "$land.compressed";

/// Field name of the compression-envelope version.
const CompressionVersionField:&str = "$land.compressionVersion";

/// Current compressed-envelope version.
const CompressionVersion:u64 = 1;

/// Field name of the absolute expiry timestamp (unix milliseconds).
const ExpiryEnvelopeField:&str = "$land.expiresAt";

/// Field name of the wrapped value inside an expiry envelope.
const ExpiryValueField:&str = "$land.value";

/// Maximum number of keys one extension may register for sync.
const MaximumSyncKeys:usize = 1024;

/// Field name of the sealed-value envelope stored for sensitive keys.
const EncryptedEnvelopeField:&str = "$land.encrypted";

/// Substrings that mark a storage key as sensitive. Matching is
/// case-insensitive and intentionally conservative; non-sensitive keys keep
/// plain JSON on disk.
const SensitiveKeyMarkers:&[&str] = &[
	"secret",
	"password",
	"passwd",
	"token",
	"credential",
	"api_key",
	"apikey",
	"api-key",
	"private_key",
	"privatekey",
	"access_key",
	"accesskey",
	"authorization",
];

/// Returns the encoded JSON size of `Value` in bytes, or 0 when it cannot be
/// serialised.
fn EncodedSize(Value:&Value) -> usize {
	let mut Counter = CountingWriter(0);

	match serde_json::to_writer(&mut Counter, Value) {
		Ok(()) => Counter.0,

		Err(_) => 0,
	}
}

/// Current wall-clock time in unix milliseconds, saturating at 0.
fn NowMilliseconds() -> u64 {
	SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}

/// Returns whether `Key` is reserved provider metadata.
fn IsReservedKey(Key:&str) -> bool { Key.starts_with(ReservedPrefix) }

/// Returns the extension owner of `Key`: the segment before the first `:` or
/// `/`, or `default` when the key has no separator or starts with one.
fn OwnerOfKey(Key:&str) -> &str {
	match Key.find(|Character:char| Character == ':' || Character == '/') {
		Some(Index) if Index > 0 => &Key[..Index],

		_ => "default",
	}
}

/// Validates a caller-supplied key. Empty, overlong and reserved keys are
/// refused.
fn ValidateStorageKey(Key:&str) -> Result<(), Error_Common::Enum> {
	if Key.is_empty() {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"Key".into(),
			Reason:"Key cannot be empty".into(),
		});
	}

	if Key.len() > MaximumKeyBytes {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"Key".into(),
			Reason:"Key length exceeds maximum allowed length of 1024 \
			        characters"
				.into(),
		});
	}

	if IsReservedKey(Key) {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"Key".into(),
			Reason:format!(
				"Key prefix '{}' is reserved for storage metadata",
				ReservedPrefix
			),
		});
	}

	Ok(())
}

/// Returns the encoded size of one owner's entries in `Map`, excluding
/// reserved metadata.
fn OwnerEncodedBytes(Map:&BBTreeMap<String, Value>, Owner:&str) -> usize {
	let mut Total = 0usize;

	let _ = Map.scan::<String, ()>(.., |Key, Value| {
		if !IsReservedKey(Key) && OwnerOfKey(Key) == Owner {
			Total = Total
				.saturating_add(Key.len())
				.saturating_add(EncodedSize(Value));
		}

		std::ops::ControlFlow::Continue(())
	});

	Total
}

/// Returns the encoded size of one owner's entries in a plain map, excluding
/// reserved metadata.
fn OwnerEncodedBytesInMap(
	Map:&HashMap<String, Value>,
	Owner:&str,
) -> usize {
	Map.iter()
		.filter(|(Key, _)| {
			!IsReservedKey(Key.as_str()) && OwnerOfKey(Key.as_str()) == Owner
		})
		.fold(0usize, |Total, (Key, Value)| {
			Total
				.saturating_add(Key.len())
				.saturating_add(EncodedSize(Value))
		})
}

/// Returns the encoded size of every non-reserved entry in a plain map.
fn TotalEncodedBytesInMap(Map:&HashMap<String, Value>) -> usize {
	Map.iter()
		.filter(|(Key, _)| !IsReservedKey(Key.as_str()))
		.fold(0usize, |Total, (Key, Value)| {
			Total
				.saturating_add(Key.len())
				.saturating_add(EncodedSize(Value))
		})
}

/// Compresses `Stored` into a gzip envelope when its encoded JSON is at least
/// `CompressionThresholdBytes` and gzip shrinks it. Values already wrapped in
/// a compression or expiry envelope are returned unchanged.
fn CompressStoredValue(Stored:&Value) -> Value {
	if Stored.get(CompressedEnvelopeField).is_some()
		|| Stored.get(ExpiryEnvelopeField).is_some()
	{
		return Stored.clone();
	}

	let Plaintext = match serde_json::to_vec(Stored) {
		Ok(Bytes) => Bytes,

		Err(_) => return Stored.clone(),
	};

	if Plaintext.len() < CompressionThresholdBytes {
		return Stored.clone();
	}

	let mut Encoder = GzEncoder::new(Vec::new(), Compression::default());

	if Encoder.write_all(&Plaintext).is_err() {
		return Stored.clone();
	}

	let Compressed = match Encoder.finish() {
		Ok(Bytes) => Bytes,

		Err(_) => return Stored.clone(),
	};

	if Compressed.len() >= Plaintext.len() {
		return Stored.clone();
	}

	let mut Envelope = serde_json::Map::new();

	Envelope.insert(
		CompressedEnvelopeField.to_string(),
		Value::String(B64.encode(&Compressed)),
	);

	Envelope.insert(
		CompressionVersionField.to_string(),
		json!(CompressionVersion),
	);

	Value::Object(Envelope)
}

/// Opens a gzip compression envelope. Returns `Some` for a value that is not
/// a compression envelope, and `None` when the envelope is unreadable or
/// written by a newer version.
fn DecompressStoredValue(Stored:&Value) -> Option<Value> {
	let Encoded = match Stored.get(CompressedEnvelopeField) {
		Some(Value::String(Encoded)) => Encoded,

		_ => return Some(Stored.clone()),
	};

	let Version = Stored
		.get(CompressionVersionField)
		.and_then(Value::as_u64)
		.unwrap_or(0);

	if Version > CompressionVersion {
		return None;
	}

	let Compressed = B64.decode(Encoded).ok()?;

	let mut Decoder = GzDecoder::new(Compressed.as_slice());

	let mut Plaintext = Vec::new();

	Decoder.read_to_end(&mut Plaintext).ok()?;

	serde_json::from_slice(&Plaintext).ok()
}

/// Wraps a stored value in an expiry envelope when `ExpiresAt` is present.
fn WrapStoredValueWithExpiry(
	Stored:Value,
	ExpiresAt:Option<u64>,
) -> Value {
	match ExpiresAt {
		Some(ExpiresAt) => {
			let mut Envelope = serde_json::Map::new();

			Envelope.insert(ExpiryValueField.to_string(), Stored);

			Envelope.insert(
				ExpiryEnvelopeField.to_string(),
				json!(ExpiresAt),
			);

			Value::Object(Envelope)
		},

		None => Stored,
	}
}

/// Result of opening one stored entry.
enum OpenOutcome {
	/// The entry is readable; the value is unsealed and decompressed.
	Value(Value),

	/// The entry's TTL elapsed; the caller may drop it.
	Expired,

	/// The entry is unreadable (bad envelope or ciphertext); callers omit it.
	Omitted,
}

#[cfg(test)]
mod Test {
	use super::*;
	use serde_json::json;

	/// Sensitive-key markers are case-insensitive and conservative.
	#[test]
	fn sensitive_keys_are_detected_case_insensitively() {
		for Key in [
			"api_key",
			"API-KEY",
			"password",
			"userToken",
			"private_key",
			"authorization",
		] {
			assert!(IsSensitiveKey(Key), "{Key}");
		}

		for Key in ["theme", "editor.fontSize", "workspace.name"] {
			assert!(!IsSensitiveKey(Key), "{Key}");
		}
	}

	/// Encoded size counts the JSON bytes and the scope total includes keys.
	#[test]
	fn encoded_size_counts_json_bytes() {
		assert_eq!(EncodedSize(&json!("abc")), 5);

		assert_eq!(EncodedSize(&json!(1)), 1);

		let mut Map = BBTreeMap::new();

		let _ = Map.insert("k".to_string(), json!("v"));

		assert_eq!(TotalEncodedBytes(&Map), 1 + 3);

		assert_eq!(MaximumScopeBytes, 64 * 1024 * 1024);
	}

	/// A sensitive value seals into the envelope and opens back to the plain
	/// value; a non-sensitive value stays plain.
	#[tokio::test]
	async fn sensitive_value_round_trips_through_the_envelope() {
		let Plain = json!({ "token": "s3cret" });

		let Sealed = SealStorageValue("api_key", Plain.clone()).await;

		assert!(
			Sealed.get(EncryptedEnvelopeField).is_some(),
			"a sensitive value must seal: {Sealed}"
		);

		assert_eq!(
			OpenStorageValue("api_key", &Sealed).await,
			Some(Plain),
			"the sealed value must open back to the plain value"
		);

		let Open = json!("plain");

		assert_eq!(SealStorageValue("theme", Open.clone()).await, Open);

		assert_eq!(OpenStorageValue("theme", &Open).await, Some(Open));
	}

	/// A tampered envelope is omitted rather than returned as ciphertext.
	#[tokio::test]
	async fn unopenable_envelope_is_omitted() {
		let Tampered = json!({ "$land.encrypted": "not-a-valid-ciphertext" });

		assert_eq!(OpenStorageValue("api_key", &Tampered).await, None);
	}
}

/// Returns whether `Key` names a sensitive value that must be sealed at rest.
fn IsSensitiveKey(Key:&str) -> bool {
	let Lower = Key.to_ascii_lowercase();

	SensitiveKeyMarkers
		.iter()
		.any(|Marker| Lower.contains(Marker))
}

/// Returns the encoded size of one whole scope map, including key bytes.
fn TotalEncodedBytes(Map:&BBTreeMap<String, Value>) -> usize {
	let mut Total = 0usize;

	let _ = Map.scan::<String, ()>(.., |Key, Value| {
		if !IsReservedKey(Key) {
			Total = Total
				.saturating_add(Key.len())
				.saturating_add(EncodedSize(Value));
		}

		std::ops::ControlFlow::Continue(())
	});

	Total
}

/// Seals a borrowed value for a sensitive key into a
/// `{ "$land.encrypted": <base64> }` envelope. Non-sensitive keys and sealing
/// failures keep the plain value.
async fn SealStorageValueRef(Key:&str, Value:&Value) -> Value {
	if !IsSensitiveKey(Key) {
		return Value.clone();
	}

	let Plaintext = match serde_json::to_string(Value) {
		Ok(Text) => Text,

		Err(Error) => {
			dev_log!(
				"storage",
				"warn: [StorageProvider] failed to serialise sensitive value \
				 for key '{}'; storing plain: {}",
				Key,
				Error
			);

			return Value.clone();
		},
	};

	match crate::IPC::WindServiceHandlers::Encryption::Encrypt::Fn(vec![
		json!(Plaintext),
	])
	.await
	{
		Ok(Sealed) => {
			match Sealed.as_str() {
				Some(Ciphertext) if !Ciphertext.is_empty() => {
					let mut Envelope = serde_json::Map::new();

					Envelope.insert(
						EncryptedEnvelopeField.to_string(),
						Value::String(Ciphertext.to_string()),
					);

					Value::Object(Envelope)
				},

				_ => Value.clone(),
			}
		},

		Err(Error) => {
			dev_log!(
				"storage",
				"warn: [StorageProvider] encryption unavailable for key '{}'; \
				 storing plain: {}",
				Key,
				Error
			);

			Value.clone()
		},
	}
}

/// Seals an owned value for a sensitive key; wrapper around
/// `SealStorageValueRef` for callers that already own the value.
async fn SealStorageValue(Key:&str, Value:Value) -> Value {
	SealStorageValueRef(Key, &Value).await
}

/// Opens a sealed value envelope for a sensitive key, returning the plain JSON
/// value. A non-sensitive key or a value that is not an envelope is returned
/// unchanged; an envelope that cannot be opened returns `None` so ciphertext
/// is never handed to a caller.
async fn OpenStorageValue(Key:&str, Stored:&Value) -> Option<Value> {
	if !IsSensitiveKey(Key) {
		return Some(Stored.clone());
	}

	let Ciphertext = match Stored.get(EncryptedEnvelopeField) {
		Some(Value::String(Ciphertext)) => Ciphertext.clone(),

		_ => return Some(Stored.clone()),
	};

	match crate::IPC::WindServiceHandlers::Encryption::Decrypt::Fn(vec![
		json!(Ciphertext),
	])
	.await
	{
		Ok(Plain) => {
			match Plain.as_str() {
				Some(Text) if !Text.is_empty() => {
					match serde_json::from_str(Text) {
						Ok(Value) => Some(Value),

						Err(Error) => {
							dev_log!(
								"storage",
								"warn: [StorageProvider] sealed value did not \
								 decode as JSON; omitting: {}",
								Error
							);

							None
						},
					}
				},

				_ => {
					dev_log!(
						"storage",
						"warn: [StorageProvider] sealed value could not be \
						 opened; omitting"
					);

					None
				},
			}
		},

		Err(Error) => {
			dev_log!(
				"storage",
				"warn: [StorageProvider] decryption unavailable; omitting \
				 sealed value: {}",
				Error
			);

			None
		},
	}
}

/// Prepares a caller value for storage: seals sensitive keys, compresses large
/// values and wraps the result in an expiry envelope when requested.
async fn PrepareStoredValue(
	Key:&str,
	Value:&Value,
	ExpiresAt:Option<u64>,
) -> Value {
	let Sealed = SealStorageValueRef(Key, Value).await;

	let Compressed = CompressStoredValue(&Sealed);

	WrapStoredValueWithExpiry(Compressed, ExpiresAt)
}

/// Opens one stored entry end to end: expiry check, decompression, then
/// decryption. Expired and unreadable entries are distinguished so callers
/// can lazily drop the former and silently omit the latter.
async fn OpenStorageEntry(
	Key:&str,
	Stored:&Value,
	NowMs:u64,
) -> OpenOutcome {
	let mut Current = Stored.clone();

	if Current.get(ExpiryEnvelopeField).is_some() {
		let ExpiresAt = match Current
			.get(ExpiryEnvelopeField)
			.and_then(Value::as_u64)
		{
			Some(ExpiresAt) => ExpiresAt,

			None => return OpenOutcome::Omitted,
		};

		if ExpiresAt <= NowMs {
			return OpenOutcome::Expired;
		}

		let Inner = Current.get(ExpiryValueField).cloned();

		match Inner {
			Some(Inner) => Current = Inner,

			None => return OpenOutcome::Omitted,
		}
	}

	let Decompressed = DecompressStoredValue(&Current);

	match Decompressed {
		Some(Decompressed) => Current = Decompressed,

		None => return OpenOutcome::Omitted,
	}

	match OpenStorageValue(Key, &Current).await {
		Some(Value) => OpenOutcome::Value(Value),

		None => OpenOutcome::Omitted,
	}
}

/// Migrates `Map` in place to `CurrentSchemaVersion`. Returns whether the map
/// changed (so the caller can queue a write). Version 0/1 maps gain the
/// version marker and large plain values are compressed.
fn MigrateStorageMap(Map:&BBTreeMap<String, Value>) -> bool {
	let Current = Map
		.read(SchemaVersionField, |_, Value| Value.as_u64())
		.flatten()
		.unwrap_or(0);

	if Current >= CurrentSchemaVersion {
		return false;
	}

	let mut Keys = Vec::new();

	let _ = Map.scan::<String, ()>(.., |Key, _| {
		if !IsReservedKey(Key) {
			Keys.push(Key.clone());
		}

		std::ops::ControlFlow::Continue(())
	});

	for Key in Keys {
		let Stored = Map.read(Key.as_str(), |_, Value| Value.clone());

		if let Some(Stored) = Stored {
			let Migrated = CompressStoredValue(&Stored);

			if Migrated != Stored {
				let _ = Map.insert(Key, Migrated);
			}
		}
	}

	let _ = Map.insert(SchemaVersionField.to_string(), json!(CurrentSchemaVersion));

	true
}

/// Builds the quota error for a refused write.
fn QuotaError(
	ArgumentName:&str,
	Reason:String,
) -> Error_Common::Enum {
	Error_Common::Enum::InvalidArgument {
		ArgumentName:ArgumentName.to_string(),

		Reason,
	}
}

/// Checks the scope and per-owner quotas for a single projected write against
/// the live map. `StoredValue` is the already-prepared value; `None` means a
/// deletion, which is always allowed.
fn CheckSingleWriteQuota(
	Map:&BBTreeMap<String, Value>,
	Key:&str,
	StoredValue:Option<&Value>,
	ArgumentName:&str,
) -> Result<(), Error_Common::Enum> {
	let Some(StoredValue) = StoredValue else {
		return Ok(());
	};

	let ExistingBytes = Map
		.read(Key, |StoredKey, Stored| {
			StoredKey
				.len()
				.saturating_add(EncodedSize(Stored))
		})
		.unwrap_or(0);

	let NewBytes = Key
		.len()
		.saturating_add(EncodedSize(StoredValue));

	let Projected = TotalEncodedBytes(Map)
		.saturating_sub(ExistingBytes)
		.saturating_add(NewBytes);

	if Projected > MaximumScopeBytes {
		return Err(QuotaError(
			ArgumentName,
			format!(
				"Storage quota exceeded: {} bytes would exceed the {} byte \
				 scope limit",
				Projected, MaximumScopeBytes
			),
		));
	}

	let Owner = OwnerOfKey(Key);

	let OwnerProjected = OwnerEncodedBytes(Map, Owner)
		.saturating_sub(ExistingBytes)
		.saturating_add(NewBytes);

	if OwnerProjected > MaximumExtensionBytes {
		return Err(QuotaError(
			ArgumentName,
			format!(
				"Extension storage quota exceeded for '{}': {} bytes would \
				 exceed the {} byte per-extension limit",
				Owner, OwnerProjected, MaximumExtensionBytes
			),
		));
	}

	Ok(())
}

/// Checks the scope and per-owner quotas for a complete plain map.
fn CheckMapQuota(
	Map:&HashMap<String, Value>,
	ArgumentName:&str,
) -> Result<(), Error_Common::Enum> {
	let Total = TotalEncodedBytesInMap(Map);

	if Total > MaximumScopeBytes {
		return Err(QuotaError(
			ArgumentName,
			format!(
				"Storage quota exceeded: {} bytes exceeds the {} byte scope \
				 limit",
				Total, MaximumScopeBytes
			),
		));
	}

	let mut Owners = HashSet::new();

	for Key in Map.keys() {
		if !IsReservedKey(Key) {
			Owners.insert(OwnerOfKey(Key).to_string());
		}
	}

	for Owner in Owners {
		let Bytes = OwnerEncodedBytesInMap(Map, &Owner);

		if Bytes > MaximumExtensionBytes {
			return Err(QuotaError(
				ArgumentName,
				format!(
					"Extension storage quota exceeded for '{}': {} bytes \
					 exceeds the {} byte per-extension limit",
					Owner, Bytes, MaximumExtensionBytes
				),
			));
		}
	}

	Ok(())
}

/// Replaces every entry of `Map` with the non-reserved entries of `Data` and
/// writes the current schema marker.
fn ReplaceStorageMap(
	Map:&BBTreeMap<String, Value>,
	Data:&HashMap<String, Value>,
) {
	let mut Keys = Vec::new();

	let _ = Map.scan::<String, ()>(.., |Key, _| {
		Keys.push(Key.clone());

		std::ops::ControlFlow::Continue(())
	});

	for Key in Keys {
		Map.remove(&Key);
	}

	for (Key, Value) in Data {
		if !IsReservedKey(Key) {
			let _ = Map.insert(Key.clone(), Value.clone());
		}
	}

	let _ = Map.insert(SchemaVersionField.to_string(), json!(CurrentSchemaVersion));
}

/// Process-wide registry of extension-declared sync keys, keyed by
/// `scope\u{1f}extensionId`.
static SyncKeyRegistry:OnceLock<Mutex<HashMap<String, Vec<String>>>> =
	OnceLock::new();

/// Returns the sync-key registry, initialising it on first use.
fn SyncKeys() -> &'static Mutex<HashMap<String, Vec<String>>> {
	SyncKeyRegistry.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Builds the registry key for one scope and extension.
fn SyncRegistryKey(IsGlobalScope:bool, ExtensionID:&str) -> String {
	format!(
		"{}\u{1f}{}",
		if IsGlobalScope { "global" } else { "workspace" },
		ExtensionID
	)
}

/// Returns the deduplicated registered sync keys for one scope.
fn RegisteredSyncKeys(IsGlobalScope:bool) -> Vec<String> {
	let Prefix = format!(
		"{}\u{1f}",
		if IsGlobalScope { "global" } else { "workspace" }
	);

	let Guard = match SyncKeys().lock() {
		Ok(Guard) => Guard,

		Err(Error) => Error.into_inner(),
	};

	let mut Seen = HashSet::new();

	let mut Keys = Vec::new();

	for (RegistryKey, EntryKeys) in Guard.iter() {
		if !RegistryKey.starts_with(&Prefix) {
			continue;
		}

		for Key in EntryKeys {
			if Seen.insert(Key.clone()) {
				Keys.push(Key.clone());
			}
		}
	}

	Keys
}

/// Decodes the JSON representation of a binary value: a base64 string, a
/// `{ "$land.binary": <base64> }` envelope, or a byte array. Returns `None`
/// for any other shape.
fn DecodeBinaryValue(Value:&Value) -> Option<Vec<u8>> {
	match Value {
		Value::String(Encoded) => B64.decode(Encoded).ok(),

		Value::Array(Items) => {
			let mut Bytes = Vec::with_capacity(Items.len());

			for Item in Items {
				let Byte = Item.as_u64()?;

				if Byte > u64::from(u8::MAX) {
					return None;
				}

				Bytes.push(Byte as u8);
			}

			Some(Bytes)
		},

		Value::Object(Object) => Object
			.get("$land.binary")
			.and_then(Value::as_str)
			.and_then(|Encoded| B64.decode(Encoded).ok()),

		_ => None,
	}
}

/// Write-coalescing debouncer for storage scope.
/// Accumulates the latest map handle and path and schedules a single
/// disk write 100 ms after the first queued mutation in a burst. The
/// snapshot is taken when the timer fires, not on every key update.
struct StorageWriteDebouncer {
	/// Latest map handle and path queued for the next flush.
	Pending:Mutex<Option<(PathBuf, Arc<BBTreeMap<String, Value>>)>>,

	/// Whether a flush task is already scheduled.
	FlushScheduled:AtomicBool,
}

impl StorageWriteDebouncer {
	/// Creates a debouncer with no pending write and no scheduled flush.
	fn new() -> Arc<Self> {
		Arc::new(Self {
			FlushScheduled:AtomicBool::new(false),
			Pending:Mutex::new(None),
		})
	}

	/// Stores the latest `Path`/`Map` pair and schedules one flush 100 ms
	/// later if none is scheduled.
	fn Queue(
		&self,

		Path:PathBuf,

		Map:Arc<BBTreeMap<String, Value>>,

		Debouncer:Arc<Self>,
	) {
		match self.Pending.lock() {
			Ok(mut Guard) => {
				*Guard = Some((Path, Map));
			},

			Err(_) => {},
		}

		if !self.FlushScheduled.swap(true, Ordering::AcqRel) {
			tokio::spawn(async move {
				tokio::time::sleep(std::time::Duration::from_millis(100)).await;

				let Item = {
					let mut Guard = Debouncer
						.Pending
						.lock()
						.unwrap_or_else(|e| e.into_inner());

					// Clear the flag AFTER taking the data so a concurrent
					// Queue() call can't sneak in between store(false) and
					// take(), see the item as "already taken", and schedule
					// a second flush that writes nothing.
					Debouncer.FlushScheduled.store(false, Ordering::Release);

					Guard.take()
				};

				match Item {
					Some((StoragePath, StorageMap)) => {
						SaveStorageToDisk(StoragePath, {
							let Eliminated:HashMap<String, Value> = StorageMap
								.range_cloned::<String, _>(..)
								.collect();

							Eliminated
						})
						.await;
					},

					_ => {},
				}
			});
		}
	}

	/// Flushes the currently pending snapshot immediately, if any. The timer
	/// task, if it is still running, finds an empty slot and writes nothing.
	async fn FlushNow(&self) {
		let Item = {
			let mut Guard = self
				.Pending
				.lock()
				.unwrap_or_else(|Error| Error.into_inner());

			self.FlushScheduled.store(false, Ordering::Release);

			Guard.take()
		};

		if let Some((StoragePath, StorageMap)) = Item {
			let Data:HashMap<String, Value> =
				StorageMap.range_cloned::<String, _>(..).collect();

			SaveStorageToDisk(StoragePath, Data).await;
		}
	}
}

/// Process-wide debouncer for global-scope memento writes.
static GlobalDebouncer:OnceLock<Arc<StorageWriteDebouncer>> = OnceLock::new();

/// Process-wide debouncer for workspace-scope memento writes.
static WorkspaceDebouncer:OnceLock<Arc<StorageWriteDebouncer>> =
	OnceLock::new();

/// Returns the initialised global-scope debouncer.
fn GetGlobalDebouncer() -> Arc<StorageWriteDebouncer> {
	GlobalDebouncer.get_or_init(StorageWriteDebouncer::new).clone()
}

/// Returns the initialised workspace-scope debouncer.
fn GetWorkSpaceDebouncer() -> Arc<StorageWriteDebouncer> {
	WorkspaceDebouncer.get_or_init(StorageWriteDebouncer::new).clone()
}

/// Queues one debounced write for `IsGlobalScope`'s path when the scope has a
/// path configured.
fn QueueStorageWrite(
	env:&MountainEnvironment,

	IsGlobalScope:bool,

	Map:Arc<BBTreeMap<String, Value>>,
) {
	let PathOption = if IsGlobalScope {
		Some(env.ApplicationState.GlobalMementoPath.lock().clone())
	} else {
		env.ApplicationState.WorkSpaceMementoPath.lock().clone()
	};

	if let Some(StoragePath) = PathOption {
		let Debouncer = if IsGlobalScope {
			GetGlobalDebouncer()
		} else {
			GetWorkSpaceDebouncer()
		};

		Debouncer.Queue(StoragePath, Map, Debouncer.clone());
	}
}

/// Flushes the pending debounced snapshot for both scopes immediately. Called
/// from the shutdown save path before the final memento write so a workspace
/// debounce window cannot be lost on exit.
pub async fn FlushAllPendingWrites() {
	GetGlobalDebouncer().FlushNow().await;

	GetWorkSpaceDebouncer().FlushNow().await;
}

/// Writes the supplied global and workspace storage maps to disk immediately,
/// bypassing the 100 ms debounce window. Called by `storage:optimize` so
/// extensions and VS Code storage services can force a checkpoint before a
/// hot-reload or workspace close.
///
/// First flushes the debouncers' pending snapshots, then writes each supplied
/// non-empty map. A path that is `None` or a map that is empty is skipped.
pub async fn FlushPendingWrites(
	GlobalPath:Option<std::path::PathBuf>,

	WorkSpacePath:Option<std::path::PathBuf>,

	GlobalData:HashMap<String, Value>,

	WorkSpaceData:HashMap<String, Value>,
) {
	FlushAllPendingWrites().await;

	match GlobalPath {
		Some(Path) => {
			if !GlobalData.is_empty() {
				SaveStorageToDisk(Path, GlobalData).await;
			}
		},

		None => {},
	}

	match WorkSpacePath {
		Some(Path) => {
			if !WorkSpaceData.is_empty() {
				SaveStorageToDisk(Path, WorkSpaceData).await;
			}
		},

		None => {},
	}
}

/// Emits `sky://storage/changed` so the shell and the workbench can observe
/// storage mutations. The payload always carries `scope`, `key`, `deleted`
/// and `value`; `value` is the unsealed value for a non-delete key update and
/// `null` for a delete or a whole-map replacement. Emission failures are
/// logged and never fail the write.
fn EmitStorageChanged(
	env:&MountainEnvironment,

	IsGlobalScope:bool,

	Key:Option<&str>,

	Deleted:bool,

	ChangedValue:Option<&Value>,
) {
	let Payload = json!({
		"deleted": Deleted,
		"key": Key,
		"scope": (if IsGlobalScope { "global" } else { "workspace" }),
		"value": (match Deleted {
			true => Value::Null,

			false => ChangedValue.cloned().unwrap_or(Value::Null),
		}),
	});

	match env
		.ApplicationHandle
		.emit::<Value>(SkyEvent::Enum::StorageChanged.AsStr(), Payload)
	{
		Ok(_) => {},

		Err(Error) => {
			dev_log!(
				"storage",
				"warn: [StorageProvider] failed to emit storage changed: {}",
				Error
			);
		},
	}
}

/// Sends `ExtHostStorage$acceptValue` to Cocoon for a global-scope key update
/// so the extension host's memento mirror fires `onDidChangeStorage` for the
/// extension id stored under `Key`. The raw `value` is the JSON text of the
/// changed memento map. Send failures are logged and never fail the write.
async fn NotifyExtHostStorageValue(
	env:&MountainEnvironment,

	Key:&str,

	ChangedValue:Option<&Value>,
) {
	if Key.is_empty() {
		return;
	}

	let Some(Value) = ChangedValue else {
		return;
	};

	let RawState = match Value {
		Value::String(Text) => Text.clone(),

		_ => Value.to_string(),
	};

	let Payload = json!({
		"key": Key,
		"shared": true,
		"value": RawState,
	});

	if let Err(Error) = crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostStorage$acceptValue".to_string(),
		Payload,
	)
	.await
	{
		dev_log!(
			"storage",
			"warn: [StorageProvider] ExtHostStorage$acceptValue failed: {:?}",
			Error
		);
	}
}

/// Shared implementation of `UpdateStorageValue` and
/// `UpdateStorageValueWithExpiry`: validates, seals, compresses, checks the
/// scope and per-owner quotas, mutates the live map, queues one debounced
/// write and emits the change event.
async fn UpdateStorageValueInternal(
	env:&MountainEnvironment,

	IsGlobalScope:bool,

	Key:String,

	ValueToSet:Option<Value>,

	ExpiresAt:Option<u64>,
) -> Result<(), Error_Common::Enum> {
	let ScopeName = if IsGlobalScope { "Global" } else { "Workspace" };

	// Per-key updates fire at every workbench state change (sidebar view
	// state, panel layout, editor tab order, telemetry opt-ins). Short-form +
	// long-form both emit under `storage-verbose` so the default log stays
	// clean; `Trace=storage-verbose` restores the original verbose tracing.
	if crate::IPC::DevLog::IsShort::Fn() {
		dev_log!("storage-verbose", "update {} {}", ScopeName, Key);
	} else {
		dev_log!(
			"storage-verbose",
			"[StorageProvider] Updating value in {} scope for key: {}",
			ScopeName,
			Key
		);
	}

	ValidateStorageKey(&Key)?;

	// If setting a value, validate it's not too large. `EncodedSize` measures
	// the encoded size without allocating the JSON string the value will be
	// serialized into again on flush.
	if let Some(ref Value) = ValueToSet {
		if EncodedSize(Value) > MaximumValueBytes {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"ValueToSet".into(),
				Reason:"Value size exceeds maximum allowed size of 10MB"
					.into(),
			});
		}
	}

	let StorageMap = if IsGlobalScope {
		env.ApplicationState
			.Configuration
			.MementoGlobalStorage
			.clone()
	} else {
		env.ApplicationState
			.Configuration
			.MementoWorkSpaceStorage
			.clone()
	};

	if MigrateStorageMap(&StorageMap) {
		QueueStorageWrite(env, IsGlobalScope, StorageMap.clone());
	}

	let Deleted = ValueToSet.is_none();

	// Seal sensitive values before they enter the map so the in-memory map
	// and the persisted file hold the same at-rest form. `ValueToSet` stays
	// available so the change event can carry the unsealed value.
	let StoredValue = match ValueToSet.as_ref() {
		Some(Value) => Some(PrepareStoredValue(&Key, Value, ExpiresAt).await),

		None => None,
	};

	CheckSingleWriteQuota(
		&StorageMap,
		&Key,
		StoredValue.as_ref(),
		"ValueToSet",
	)?;

	// Perform the in-memory update. The debouncer takes the map handle and
	// snapshots it when the timer fires.
	match StoredValue {
		Some(Value) => {
			let _ = StorageMap.insert(Key.clone(), Value);
		},

		None => {
			StorageMap.remove(&Key);
		},
	}

	QueueStorageWrite(env, IsGlobalScope, StorageMap);

	EmitStorageChanged(
		env,
		IsGlobalScope,
		Some(Key.as_str()),
		Deleted,
		if Deleted { None } else { ValueToSet.as_ref() },
	);

	if IsGlobalScope && !Deleted {
		NotifyExtHostStorageValue(env, Key.as_str(), ValueToSet.as_ref()).await;
	}

	Ok(())
}

#[async_trait]
impl Storage::Provider::Trait for MountainEnvironment {
	/// Retrieves a value from either global or workspace storage.
	///
	/// Returns `Ok(None)` for an empty key.
	///
	/// # Errors
	///
	/// Returns `InvalidArgument` when the key exceeds 1024 bytes.
	async fn GetStorageValue(
		&self,

		IsGlobalScope:bool,

		Key:&str,
	) -> Result<Option<Value>, Error_Common::Enum> {
		dev_log!(
			"storage",
			"[StorageProvider] Getting value from {} scope for key: {}",
			(if IsGlobalScope { "Global" } else { "Workspace" }),
			Key
		);

		// Validate key to prevent injection or invalid storage paths
		if Key.is_empty() {
			return Ok(None);
		}

		if Key.len() > MaximumKeyBytes {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"Key".into(),
				Reason:"Key length exceeds maximum allowed length of 1024 \
				        characters"
					.into(),
			});
		}

		if IsReservedKey(Key) {
			return Ok(None);
		}

		let StorageMap = if IsGlobalScope {
			&self.ApplicationState.Configuration.MementoGlobalStorage
		} else {
			&self.ApplicationState.Configuration.MementoWorkSpaceStorage
		};

		if MigrateStorageMap(StorageMap) {
			QueueStorageWrite(self, IsGlobalScope, Arc::clone(StorageMap));
		}

		let Stored = StorageMap.read(Key, |_, Value| Value.clone());

		match Stored {
			Some(Stored) => {
				match OpenStorageEntry(Key, &Stored, NowMilliseconds()).await {
					OpenOutcome::Value(Value) => Ok(Some(Value)),

					OpenOutcome::Expired => {
						StorageMap.remove(Key);

						QueueStorageWrite(
							self,
							IsGlobalScope,
							Arc::clone(StorageMap),
						);

						EmitStorageChanged(
							self,
							IsGlobalScope,
							Some(Key),
							true,
							None,
						);

						Ok(None)
					},

					OpenOutcome::Omitted => Ok(None),
				}
			},

			None => Ok(None),
		}
	}

	/// Updates or deletes a value in either global or workspace storage.
	///
	/// A `None` value deletes the key. Validates the key length and the
	/// encoded value size, enforces the per-scope quota, seals a sensitive
	/// value, then queues a debounced write and emits `sky://storage/changed`.
	///
	/// # Errors
	///
	/// Returns `InvalidArgument` for an empty or overlong key, a value whose
	/// encoded JSON exceeds 10 MB, or a write that would exceed the 64 MB
	/// per-scope quota.
	async fn UpdateStorageValue(
		&self,

		IsGlobalScope:bool,

		Key:String,

		ValueToSet:Option<Value>,
	) -> Result<(), Error_Common::Enum> {
		UpdateStorageValueInternal(
			self,
			IsGlobalScope,
			Key,
			ValueToSet,
			None,
		)
		.await
	}

	/// Updates or deletes a value with an optional absolute expiry timestamp.
	async fn UpdateStorageValueWithExpiry(
		&self,

		IsGlobalScope:bool,

		Key:String,

		ValueToSet:Option<Value>,

		ExpiresAtUnixMilliseconds:Option<u64>,
	) -> Result<(), Error_Common::Enum> {
		UpdateStorageValueInternal(
			self,
			IsGlobalScope,
			Key,
			ValueToSet,
			ExpiresAtUnixMilliseconds,
		)
		.await
	}

	/// Retrieves the entire storage map for a given scope.
	async fn GetAllStorage(
		&self,

		IsGlobalScope:bool,
	) -> Result<Value, Error_Common::Enum> {
		dev_log!(
			"storage-verbose",
			"[StorageProvider] Getting all values from {} scope.",
			(if IsGlobalScope { "Global" } else { "Workspace" })
		);

		let StorageMap = if IsGlobalScope {
			&self.ApplicationState.Configuration.MementoGlobalStorage
		} else {
			&self.ApplicationState.Configuration.MementoWorkSpaceStorage
		};

		if MigrateStorageMap(StorageMap) {
			QueueStorageWrite(self, IsGlobalScope, Arc::clone(StorageMap));
		}

		// Snapshot the entries first, then open any sealed/compressed/expiring
		// envelopes. The scan closure is synchronous, so decryption cannot run
		// inside it.
		let mut Entries:Vec<(String, Value)> = Vec::new();

		let _ = StorageMap.scan::<String, ()>(.., |Key, Value| {
			if !IsReservedKey(Key) {
				Entries.push((Key.clone(), Value.clone()));
			}

			std::ops::ControlFlow::Continue(())
		});

		let mut Object = serde_json::Map::new();

		let NowMs = NowMilliseconds();

		let mut ExpiredKeys = Vec::new();

		for (Key, Stored) in Entries {
			match OpenStorageEntry(&Key, &Stored, NowMs).await {
				OpenOutcome::Value(Value) => {
					Object.insert(Key, Value);
				},

				OpenOutcome::Expired => {
					ExpiredKeys.push(Key);
				},

				OpenOutcome::Omitted => {},
			}
		}

		if !ExpiredKeys.is_empty() {
			for Key in &ExpiredKeys {
				StorageMap.remove(Key.as_str());
			}

			QueueStorageWrite(self, IsGlobalScope, Arc::clone(StorageMap));

			for Key in &ExpiredKeys {
				EmitStorageChanged(
					self,
					IsGlobalScope,
					Some(Key.as_str()),
					true,
					None,
				);
			}
		}

		Ok(Value::Object(Object))
	}

	/// Overwrites the entire storage map for a given scope and persists it.
	///
	/// # Errors
	///
	/// Returns a serde error when `FullState` is not a JSON object of values,
	/// and `InvalidArgument` when the sealed state would exceed the 64 MB
	/// per-scope quota.
	async fn SetAllStorage(
		&self,

		IsGlobalScope:bool,

		FullState:Value,
	) -> Result<(), Error_Common::Enum> {
		dev_log!(
			"storage-verbose",
			"[StorageProvider] Setting all values for {} scope.",
			(if IsGlobalScope { "Global" } else { "Workspace" })
		);

		let mut DeserializedState:HashMap<String, Value> =
			serde_json::from_value(FullState)?;

		// Reserved metadata supplied by the caller is dropped: the provider
		// owns `$land.*`.
		DeserializedState.retain(|Key, _| !IsReservedKey(Key));

		// Validate every key and value before sealing so a refused bulk write
		// leaves the existing state untouched.
		for (Key, Value) in &DeserializedState {
			ValidateStorageKey(Key)?;

			if EncodedSize(Value) > MaximumValueBytes {
				return Err(QuotaError(
					"FullState",
					format!(
						"Value for key '{}' exceeds the maximum allowed size \
						 of 10MB",
						Key
					),
				));
			}
		}

		// Seal sensitive entries and compress large ones before they enter the
		// map. Validate the quotas before mutating anything.
		let ExistingKeys:Vec<String> =
			DeserializedState.keys().cloned().collect();

		for ExistingKey in ExistingKeys {
			if let Some(Value) = DeserializedState.remove(&ExistingKey) {
				let Stored =
					PrepareStoredValue(&ExistingKey, &Value, None).await;

				DeserializedState.insert(ExistingKey, Stored);
			}
		}

		CheckMapQuota(&DeserializedState, "FullState")?;

		let StorageMap = if IsGlobalScope {
			self.ApplicationState
				.Configuration
				.MementoGlobalStorage
				.clone()
		} else {
			self.ApplicationState
				.Configuration
				.MementoWorkSpaceStorage
				.clone()
		};

		ReplaceStorageMap(&StorageMap, &DeserializedState);

		QueueStorageWrite(self, IsGlobalScope, StorageMap);

		EmitStorageChanged(self, IsGlobalScope, None, false, None);

		Ok(())
	}

	/// Enumerates every readable key in one scope.
	async fn GetStorageKeys(
		&self,

		IsGlobalScope:bool,
	) -> Result<Vec<String>, Error_Common::Enum> {
		let All = <Self as Storage::Provider::Trait>::GetAllStorage(
			self,
			IsGlobalScope,
		)
		.await?;

		Ok(All
			.as_object()
			.map(|Object| {
				Object.keys().cloned().collect::<Vec<String>>()
			})
			.unwrap_or_default())
	}

	/// Enumerates every readable key/value pair in one scope.
	async fn GetStorageEntries(
		&self,

		IsGlobalScope:bool,
	) -> Result<Vec<Storage::DTO::StorageEntry>, Error_Common::Enum> {
		let All = <Self as Storage::Provider::Trait>::GetAllStorage(
			self,
			IsGlobalScope,
		)
		.await?;

		Ok(All
			.as_object()
			.map(|Object| {
				Object
					.iter()
					.map(|(Key, Value)| Storage::DTO::StorageEntry {
						Key:Key.clone(),
						Value:Value.clone(),
					})
					.collect::<Vec<Storage::DTO::StorageEntry>>()
			})
			.unwrap_or_default())
	}

	/// Changes the expiry timestamp of an existing key without rewriting its
	/// value. `None` removes the expiry.
	async fn SetStorageExpiry(
		&self,

		IsGlobalScope:bool,

		Key:String,

		ExpiresAtUnixMilliseconds:Option<u64>,
	) -> Result<(), Error_Common::Enum> {
		ValidateStorageKey(&Key)?;

		let StorageMap = if IsGlobalScope {
			&self.ApplicationState.Configuration.MementoGlobalStorage
		} else {
			&self.ApplicationState.Configuration.MementoWorkSpaceStorage
		};

		if MigrateStorageMap(StorageMap) {
			QueueStorageWrite(self, IsGlobalScope, Arc::clone(StorageMap));
		}

		let Stored = match StorageMap.read(Key.as_str(), |_, Value| Value.clone())
		{
			Some(Stored) => Stored,

			None => return Ok(()),
		};

		let mut Inner = Stored.clone();

		if Stored.get(ExpiryEnvelopeField).is_some() {
			match Stored.get(ExpiryValueField) {
				Some(Value) => Inner = Value.clone(),

				None => {
					return Err(Error_Common::Enum::InvalidArgument {
						ArgumentName:"Key".into(),
						Reason:format!(
							"Stored expiry envelope for '{}' has no value field",
							Key
						),
					});
				},
			}
		}

		let NewStored =
			WrapStoredValueWithExpiry(Inner, ExpiresAtUnixMilliseconds);

		CheckSingleWriteQuota(
			StorageMap,
			&Key,
			Some(&NewStored),
			"ExpiresAtUnixMilliseconds",
		)?;

		let NewStoredForOpen = NewStored.clone();

		let _ = StorageMap.insert(Key.clone(), NewStored);

		QueueStorageWrite(self, IsGlobalScope, Arc::clone(StorageMap));

		match OpenStorageEntry(&Key, &NewStoredForOpen, NowMilliseconds()).await {
			OpenOutcome::Value(Value) => {
				EmitStorageChanged(
					self,
					IsGlobalScope,
					Some(Key.as_str()),
					false,
					Some(&Value),
				);
			},

			OpenOutcome::Expired | OpenOutcome::Omitted => {
				StorageMap.remove(Key.as_str());

				QueueStorageWrite(self, IsGlobalScope, Arc::clone(StorageMap));

				EmitStorageChanged(
					self,
					IsGlobalScope,
					Some(Key.as_str()),
					true,
					None,
				);
			},
		}

		Ok(())
	}

	/// Returns the absolute expiry timestamp for a key, or `None`.
	async fn GetStorageExpiry(
		&self,

		IsGlobalScope:bool,

		Key:&str,
	) -> Result<Option<u64>, Error_Common::Enum> {
		if Key.is_empty() || IsReservedKey(Key) {
			return Ok(None);
		}

		if Key.len() > MaximumKeyBytes {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"Key".into(),
				Reason:"Key length exceeds maximum allowed length of 1024 \
				        characters"
					.into(),
			});
		}

		let StorageMap = if IsGlobalScope {
			&self.ApplicationState.Configuration.MementoGlobalStorage
		} else {
			&self.ApplicationState.Configuration.MementoWorkSpaceStorage
		};

		let Stored = StorageMap.read(Key, |_, Value| Value.clone());

		Ok(Stored
			.and_then(|Stored| {
				Stored
					.get(ExpiryEnvelopeField)
					.and_then(Value::as_u64)
			}))
	}

	/// Stores raw binary bytes as a base64 JSON string.
	async fn SetStorageBinary(
		&self,

		IsGlobalScope:bool,

		Key:String,

		Bytes:Vec<u8>,
	) -> Result<(), Error_Common::Enum> {
		ValidateStorageKey(&Key)?;

		if Bytes.len() > MaximumValueBytes {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"Bytes".into(),
				Reason:"Binary value exceeds maximum allowed size of 10MB"
					.into(),
			});
		}

		let Encoded = B64.encode(&Bytes);

		let ValueToSet = Value::String(Encoded.clone());

		let StorageMap = if IsGlobalScope {
			&self.ApplicationState.Configuration.MementoGlobalStorage
		} else {
			&self.ApplicationState.Configuration.MementoWorkSpaceStorage
		};

		if MigrateStorageMap(StorageMap) {
			QueueStorageWrite(self, IsGlobalScope, Arc::clone(StorageMap));
		}

		let Stored = PrepareStoredValue(&Key, &ValueToSet, None).await;

		CheckSingleWriteQuota(
			StorageMap,
			&Key,
			Some(&Stored),
			"Bytes",
		)?;

		let _ = StorageMap.insert(Key.clone(), Stored);

		QueueStorageWrite(self, IsGlobalScope, Arc::clone(StorageMap));

		EmitStorageChanged(
			self,
			IsGlobalScope,
			Some(Key.as_str()),
			false,
			Some(&ValueToSet),
		);

		Ok(())
	}

	/// Reads raw binary bytes stored under a key.
	async fn GetStorageBinary(
		&self,

		IsGlobalScope:bool,

		Key:&str,
	) -> Result<Option<Vec<u8>>, Error_Common::Enum> {
		if Key.is_empty() || IsReservedKey(Key) {
			return Ok(None);
		}

		if Key.len() > MaximumKeyBytes {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"Key".into(),
				Reason:"Key length exceeds maximum allowed length of 1024 \
				        characters"
					.into(),
			});
		}

		let StorageMap = if IsGlobalScope {
			&self.ApplicationState.Configuration.MementoGlobalStorage
		} else {
			&self.ApplicationState.Configuration.MementoWorkSpaceStorage
		};

		if MigrateStorageMap(StorageMap) {
			QueueStorageWrite(self, IsGlobalScope, Arc::clone(StorageMap));
		}

		let Stored = match StorageMap.read(Key, |_, Value| Value.clone()) {
			Some(Stored) => Stored,

			None => return Ok(None),
		};

		match OpenStorageEntry(Key, &Stored, NowMilliseconds()).await {
			OpenOutcome::Value(Value) => Ok(DecodeBinaryValue(&Value)),

			OpenOutcome::Expired => {
				StorageMap.remove(Key);

				QueueStorageWrite(self, IsGlobalScope, Arc::clone(StorageMap));

				EmitStorageChanged(
					self,
					IsGlobalScope,
					Some(Key),
					true,
					None,
				);

				Ok(None)
			},

			OpenOutcome::Omitted => Ok(None),
		}
	}

	/// Applies a batch of `(key, Option<value>)` operations atomically.
	async fn ApplyStorageTransaction(
		&self,

		IsGlobalScope:bool,

		Operations:Vec<(String, Option<Value>)>,
	) -> Result<(), Error_Common::Enum> {
		let StorageMap = if IsGlobalScope {
			self.ApplicationState
				.Configuration
				.MementoGlobalStorage
				.clone()
		} else {
			self.ApplicationState
				.Configuration
				.MementoWorkSpaceStorage
				.clone()
		};

		if MigrateStorageMap(&StorageMap) {
			QueueStorageWrite(self, IsGlobalScope, StorageMap.clone());
		}

		// Stage every operation into a plain snapshot first. Any validation or
		// quota failure returns before the live map is touched, so the
		// rollback is simply "never mutate".
		let mut Staged:HashMap<String, Value> = StorageMap
			.range_cloned::<String, _>(..)
			.filter(|(Key, _)| !IsReservedKey(Key))
			.collect();

		let mut Emitted:Vec<(String, bool, Option<Value>)> = Vec::new();

		for (Key, ValueToSet) in Operations {
			ValidateStorageKey(&Key)?;

			match ValueToSet {
				Some(Value) => {
					if EncodedSize(&Value) > MaximumValueBytes {
						return Err(Error_Common::Enum::InvalidArgument {
							ArgumentName:"Operations".into(),
							Reason:format!(
								"Value for key '{}' exceeds the maximum \
								 allowed size of 10MB",
								Key
							),
						});
					}

					let Stored =
						PrepareStoredValue(&Key, &Value, None).await;

					Staged.insert(Key.clone(), Stored);

					Emitted.push((Key, false, Some(Value)));
				},

				None => {
					Staged.remove(&Key);

					Emitted.push((Key, true, None));
				},
			}
		}

		CheckMapQuota(&Staged, "Operations")?;

		ReplaceStorageMap(&StorageMap, &Staged);

		QueueStorageWrite(self, IsGlobalScope, StorageMap);

		for (Key, Deleted, Value) in Emitted {
			EmitStorageChanged(
				self,
				IsGlobalScope,
				Some(Key.as_str()),
				Deleted,
				Value.as_ref(),
			);
		}

		Ok(())
	}

	/// Records the keys one extension wants included in Settings Sync.
	async fn RegisterStorageKeysToSync(
		&self,

		IsGlobalScope:bool,

		ExtensionID:String,

		Keys:Vec<String>,
	) -> Result<(), Error_Common::Enum> {
		if ExtensionID.is_empty() || ExtensionID.len() > 128 {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"ExtensionID".into(),
				Reason:"ExtensionID must be between 1 and 128 bytes".into(),
			});
		}

		if Keys.len() > MaximumSyncKeys {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"Keys".into(),
				Reason:format!(
					"At most {} keys may be registered for sync",
					MaximumSyncKeys
				),
			});
		}

		let mut Seen = HashSet::new();

		let mut Validated = Vec::new();

		for Key in Keys {
			ValidateStorageKey(&Key)?;

			if Seen.insert(Key.clone()) {
				Validated.push(Key);
			}
		}

		let RegistryKey = SyncRegistryKey(IsGlobalScope, &ExtensionID);

		let mut Guard = match SyncKeys().lock() {
			Ok(Guard) => Guard,

			Err(Error) => Error.into_inner(),
		};

		let _ = Guard.insert(RegistryKey, Validated);

		Ok(())
	}

	/// Exports the registered sync keys for one scope as
	/// `{ schemaVersion, entries, updatedAt }`.
	async fn GetStorageSyncPayload(
		&self,

		IsGlobalScope:bool,
	) -> Result<Value, Error_Common::Enum> {
		let StorageMap = if IsGlobalScope {
			&self.ApplicationState.Configuration.MementoGlobalStorage
		} else {
			&self.ApplicationState.Configuration.MementoWorkSpaceStorage
		};

		if MigrateStorageMap(StorageMap) {
			QueueStorageWrite(self, IsGlobalScope, Arc::clone(StorageMap));
		}

		let Keys = RegisteredSyncKeys(IsGlobalScope);

		let mut Entries = serde_json::Map::new();

		let NowMs = NowMilliseconds();

		let mut ExpiredKeys = Vec::new();

		for Key in Keys {
			let Stored = match StorageMap.read(Key.as_str(), |_, Value| Value.clone())
			{
				Some(Stored) => Stored,

				None => continue,
			};

			match OpenStorageEntry(&Key, &Stored, NowMs).await {
				OpenOutcome::Value(Value) => {
					Entries.insert(Key, Value);
				},

				OpenOutcome::Expired => ExpiredKeys.push(Key),

				OpenOutcome::Omitted => {},
			}
		}

		if !ExpiredKeys.is_empty() {
			for Key in &ExpiredKeys {
				StorageMap.remove(Key.as_str());
			}

			QueueStorageWrite(self, IsGlobalScope, Arc::clone(StorageMap));

			for Key in &ExpiredKeys {
				EmitStorageChanged(
					self,
					IsGlobalScope,
					Some(Key.as_str()),
					true,
					None,
				);
			}
		}

		Ok(json!({
			"entries": Value::Object(Entries),
			"schemaVersion": CurrentSchemaVersion,
			"updatedAt": NowMs,
		}))
	}

	/// Merges a sync payload (`{ entries, schemaVersion? }` or a bare entries
	/// object) into one scope. Returns the number of keys in the payload.
	async fn ApplyStorageSyncPayload(
		&self,

		IsGlobalScope:bool,

		Payload:Value,
	) -> Result<usize, Error_Common::Enum> {
		if let Some(Version) = Payload.get("schemaVersion").and_then(Value::as_u64)
		{
			if Version > CurrentSchemaVersion {
				return Err(Error_Common::Enum::InvalidArgument {
					ArgumentName:"Payload".into(),
					Reason:format!(
						"Sync payload schema version {} is newer than the \
						 supported version {}",
						Version, CurrentSchemaVersion
					),
				});
			}
		}

		let Entries = Payload.get("entries").cloned().unwrap_or(Payload);

		let Object = Entries.as_object().ok_or_else(|| {
			Error_Common::Enum::InvalidArgument {
				ArgumentName:"Payload".into(),
				Reason:"Sync payload must contain an entries object".into(),
			}
		})?;

		let mut Operations = Vec::new();

		for (Key, Value) in Object {
			Operations.push((Key.clone(), Some(Value.clone())));
		}

		let Count = Operations.len();

		<Self as Storage::Provider::Trait>::ApplyStorageTransaction(
			self,
			IsGlobalScope,
			Operations,
		)
		.await?;

		Ok(Count)
	}

	/// Records a listener for storage changes.
	async fn OnDidChangeStorage(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"storage.onDidChangeStorage",
			ListenerHandle,
		);

		Ok(())
	}
}

// --- Internal Helper Functions ---

/// Writes `Data` as pretty JSON to `Path` via a sibling `.tmp` file and a
/// rename; serialisation and filesystem failures are logged and return.
async fn SaveStorageToDisk(Path:PathBuf, Data:HashMap<String, Value>) {
	// Fires on every `storage:updateItems` that mutates the global map
	// (~50 per session during workbench boot alone). The failure path
	// below logs unconditionally; the success path is per-call noise.
	dev_log!(
		"storage-verbose",
		"[StorageProvider] Persisting storage to disk: {}",
		Path.display()
	);

	match serde_json::to_string_pretty(&Data) {
		Ok(JSONString) => {
			match Path.parent() {
				Some(ParentDirectory) => {
					match fs::create_dir_all(ParentDirectory).await {
						Err(Error) => {
							dev_log!(
								"storage",
								"error: [StorageProvider] Failed to create \
								 parent directory for '{}': {}",
								Path.display(),
								Error
							);

							return;
						},

						Ok(_) => {},
					}
				},

				None => {},
			}

			// Atomic write: persist to a sibling temp file, then rename over
			// the target. `rename` is atomic on POSIX, so a crash mid-write
			// leaves the previous storage file intact instead of truncated
			// JSON.
			let TempPath = {
				let mut TempOSString = Path.as_os_str().to_os_string();

				TempOSString.push(".tmp");

				PathBuf::from(TempOSString)
			};

			match fs::write(&TempPath, JSONString).await {
				Err(Error) => {
					dev_log!(
						"storage",
						"error: [StorageProvider] Failed to write temp \
						 storage file '{}': {}",
						TempPath.display(),
						Error
					);

					return;
				},

				Ok(_) => {},
			}

			match fs::rename(&TempPath, &Path).await {
				Err(Error) => {
					dev_log!(
						"storage",
						"error: [StorageProvider] Failed to rename temp \
						 storage file '{}' over '{}': {}",
						TempPath.display(),
						Path.display(),
						Error
					);

					let _ = fs::remove_file(&TempPath).await;
				},

				Ok(_) => {},
			}
		},

		Err(Error) => {
			dev_log!(
				"storage",
				"error: [StorageProvider] Failed to serialize storage data \
				 for '{}': {}",
				Path.display(),
				Error
			);
		},
	}
}
