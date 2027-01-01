//! # LibraryMountain::IPC::ChannelServer::StorageChannel: vanilla `storage` channel adapter
//!
//! ## Contract
//!
//! - `Outcome::StorageChannelOutcomeRow { Value, Changes }`: the JSON result
//!   plus the storage changes (`(key, Some(value))` for a write, `(key, None)`
//!   for a delete) the caller publishes as `onDidChangeStorage`.
//! - `Call::Fn(Transport: &dyn RendererTransport, Command: &str, Arg: &Value)
//!   -> Result<Outcome, String>`: implements the vanilla
//!   `StorageDatabaseChannel` commands over Mountain's
//!   `Storage::Provider::Trait`; the transport supplies the Tauri handle that
//!   owns the managed runtime:
//!   - `getValue` `{ key }` -> stored value or `null`;
//!   - `getItems` -> `[[key, value], ...]` tuples of the scope;
//!   - `updateItems` `{ insert?: [[key, value], ...], delete?: [key, ...] }` ->
//!     writes/deletes each entry, returns `null`;
//!   - `compareAndSwap` `{ key, expectedValue, newValue }` -> `{ swapped,
//!     currentValue }`;
//!   - `optimize` -> delegates to
//!     `Operations::DispatchRendererMethod::Fn(Transport, "storage:optimize",
//!     [], None)`;
//!   - `isUsed` -> `false` (Mountain keeps JSON mementos, no sqlite path);
//!   - `getFallbackApplicationStorageItems` -> `[]`.
//! - Scope: a non-null `Arg.workspace` selects workspace storage (`IsGlobal =
//!   false`); every other scope (application, profile, applicationShared) maps
//!   to global storage (`IsGlobal = true`), matching Mountain's two-scope
//!   provider model.
//! - Refuses an unknown command with `Method not found: storage.<command>`, a
//!   missing/non-string `key` with an explicit message, and provider failures
//!   with `Context("...")` error text (mechanism: `Result`).
//! - `MUST` return `null` for a missing key (vanilla `getValue` contract).
//!
//! ## Limits
//!
//! - `profile` and `applicationShared` scopes collapse to global storage.
//! - `onDidChangeStorage` is published only for writes made through this
//!   channel's `updateItems` (the `sky://storage/changed` path is not bridged
//!   here).
//! - `isUsed` is always `false`; `optimize` flushes through the storage router.

pub mod Outcome;

pub mod IsWorkspace;

pub mod GlobalScope;

pub mod ProviderOf;

pub mod KeyOf;

pub mod Call;
