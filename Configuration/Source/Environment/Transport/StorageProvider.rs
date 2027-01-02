//! # LibraryMountain::Environment::Transport::StorageProvider: `Storage::Provider::Trait` over JSON memento files
//!
//! ## Contract
//!
//! - `GetStorageValue(<IsGlobal>, <Key>) -> Result<Option<Value>,
//!   Error_Common::Enum>`: reads the in-memory memento map and opens an
//!   encrypted envelope when present; an empty key returns `Ok(None)` and a key
//!   over 1024 bytes returns `InvalidArgument`.
//! - `UpdateStorageValue(<IsGlobal>, <Key>, <Value>) -> Result<(),
//!   Error_Common::Enum>`: validates the key (non-empty, at most 1024 bytes)
//!   and the encoded value (at most 10 MB), updates the map, queues a debounced
//!   write, and emits `sky://storage/changed` with `{ scope, key, deleted,
//!   value }`; `value` is the unsealed value for an update and `null` for a
//!   delete. A non-deleted global-scope update for a watched shared extension
//!   id also sends the ext host `ExtHostStorage$acceptValue` (`{ shared: true,
//!   key, value }`, `value` being the raw JSON text of the extension's memento
//!   map) so `onDidChangeStorage` fires for that extension. Ordinary workbench
//!   storage keys are not broadcast.
//! - `GetAllStorage(<IsGlobal>) -> Result<Value, Error_Common::Enum>` /
//!   `SetAllStorage(<IsGlobal>, <State>) -> Result<(), Error_Common::Enum>`:
//!   read or replace the whole map (opening sealed/compressed/expiring values
//!   on read and sealing/compressing values on write); `SetAllStorage` queues a
//!   debounced write and emits `sky://storage/changed` with `key: null,
//!   deleted: false, value: null`.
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
//!   `authorization`, case-insensitively) into a `{ "$land.encrypted": <base64>
//!   }` envelope using the machine-derived AES-256-GCM key, and open the
//!   envelope on read; non-sensitive values stay plain JSON.
//! - `MUST` persist atomically through the shared `Hosted::Persistence::Store`
//!   owner (via `MementoStore::Save` / `MementoStore::Queue`): the owner writes
//!   the versioned record through `Hosted::File::Writes::WriteAtomic` (unique sibling
//!   temporary and rename) and migrates legacy bare-map files on read.
//! - `MUST` coalesce rapid writes per scope through the owner's 100 ms
//!   debounced flush (`QueueStorageWrite` -> `MementoStore::Queue` ->
//!   `Hosted::Persistence::Store::Queue_Lazy`); the owner keeps only the latest
//!   deferred snapshot provider per path, resolves it from the live map at
//!   timer/flush time and serializes writes by generation.
//! - `MUST` enforce an 8 MB encoded-size quota per extension owner in addition
//!   to the 64 MB scope quota. The owner of a key is the segment before the
//!   first `:` or `/` (`publisher.extension:key` or `publisher.extension/key`);
//!   keys without a separator belong to `default`.
//! - `MUST` compress stored values whose encoded JSON is at least 4 KB into a
//!   `{ "$land.compressed": <base64 gzip>, "$land.compressionVersion": 1 }`
//!   envelope when gzip actually shrinks the value, and transparently
//!   decompress on read.
//! - `MUST` persist a `$land.schemaVersion` marker (current version `2`) and
//!   migrate older maps on read: version 0/1 maps gain the marker and large
//!   plain values are compressed. `$land.*` keys are reserved metadata and are
//!   hidden from every public read.
//! - `MUST` support per-key TTL: a value with an expiry is stored as `{
//!   "$land.value": <stored>, "$land.expiresAt": <unix ms> }`; reads return
//!   `Ok(None)` (and lazily drop the key) once expired.
//! - `MUST` support binary values through `SetStorageBinary` /
//!   `GetStorageBinary`; binary is stored as a base64 JSON string so the
//!   ordinary sealing, compression, TTL and quota paths apply.
//! - `MUST` apply `ApplyStorageTransaction` atomically: all operations are
//!   validated and staged before the live map is replaced, so a failure leaves
//!   the previous map untouched (rollback = no mutation).
//! - `MUST` record extension sync keys through `RegisterStorageKeysToSync` and
//!   exchange `{ schemaVersion, entries, updatedAt }` payloads through
//!   `GetStorageSyncPayload` / `ApplyStorageSyncPayload`.
//! - `MUST` flush every live persistence store from `FlushAllPendingWrites`
//!   (`MementoStore::Flush_All`); the shutdown save path calls it before
//!   persisting the global memento.
//! - Refuses invalid keys/values with `InvalidArgument` (mechanism: `Result`);
//!   persistence and emit failures are logged and never propagated.
//!
//! ## Limits
//!
//! - Persistence is best-effort: direct saves log and return on serialisation,
//!   directory, write or rename failure; a debounced timer write failure is
//!   discarded by the owner; no retry is attempted.
//! - `FlushPendingWrites` first flushes every queued persistence snapshot and
//!   then writes the maps passed to it; it does not clear the supplied maps.
//! - A shutdown that does not call `FlushAllPendingWrites` (or the
//!   `FlushPendingWrites` path) can still lose the last debounce window.
//! - `SetAllStorage` validates keys (non-empty, at most 1024 bytes), values (at
//!   most 10 MB each) and the scope/extension quotas; a non-object `FullState`
//!   returns the serde error. Reserved `$land.*` keys in `FullState` are
//!   dropped.
//! - Encryption is best-effort at rest: when the machine key cannot be derived
//!   the sensitive value is stored as plain JSON and a warning is logged. A
//!   sealed value that fails to open is omitted (read returns `Ok(None)`,
//!   `GetAllStorage` skips the key) rather than leaking ciphertext.
//! - Sealed values are bound to the machine-derived key; a changed machine id
//!   makes previously sealed values unreadable (omitted as above).
//! - Quota accounting scans the whole scope map and measures encoded JSON sizes
//!   (including sealed and compressed envelopes); key bytes are included.
//!   Per-extension accounting derives the owner from the key prefix, so a key
//!   without `:` or `/` counts against `default`.
//! - Direct readers of `MementoGlobalStorage` / `MementoWorkSpaceStorage`
//!   (outside this provider) see the sealed/compressed envelopes for
//!   sensitive/large keys and the reserved `$land.*` metadata.
//! - Under `ReactorMementos` the provider works on a fresh working copy of the
//!   scope handle's latest immutable snapshot and commits every mutation
//!   through the scope actor (`ReplaceSnapshot` / `ClearValue`), then queues
//!   that committed snapshot on the shared persistence store for the debounced
//!   disk write. Direct field readers therefore observe the same published
//!   snapshots as the provider.
//! - `OnDidChangeStorage` records its listener handle in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only and delivers
//!   nothing; storage writes fan out through `sky://storage/changed`.
//! - Air sync has no transport in Mountain: `RegisterStorageKeysToSync` and the
//!   payload methods are real local state, but nothing pushes or pulls those
//!   payloads to/from an Air service.
//! - A transaction with many operations still seals/compresses each value
//!   before staging; the rollback is "no mutation", not an undo log.
//! - Compression is gzip of the JSON form and only when it shrinks the value;
//!   the envelope is itself plain JSON and adds overhead for small values.
//! - TTL is checked on read (lazy expiry); there is no background sweeper, so
//!   an expired key stays on disk until it is next read, enumerated, migrated
//!   or replaced.
//! - `$land.*` is reserved: callers cannot read or write those keys through
//!   this provider.

pub mod Compression;

pub mod Constants;

pub mod Contract;

pub mod Debouncer;

pub mod Events;

pub mod Migration;

pub mod Quota;

pub mod Sealing;

pub mod Sync;

pub mod Validation;

pub mod WatchExtensionStorage;

#[cfg(test)]
mod Test;
