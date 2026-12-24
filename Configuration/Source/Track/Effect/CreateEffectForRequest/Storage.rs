//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Storage: storage methods
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: returns true for `Storage.Get`, `Storage.Set`,
//!   `Storage.GetItems` and the MainThread storage methods
//!   `initializeExtensionStorage`, `setValue` and
//!   `registerExtensionStorageKeysToSync`.
//! - `CreateEffect::Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for a matched method and returns `None`
//!   otherwise.
//! - `Storage.Get` returns the stored value (`null` when absent) and
//!   `Storage.Set` returns `null`; `Storage.GetItems` returns `[[key, value]]`
//!   tuples.
//! - `registerExtensionStorageKeysToSync(shared, extensionId, keys)` records
//!   the extension's sync key set through
//!   `Storage::Provider::Trait::RegisterStorageKeysToSync` and returns `null`;
//!   a provider refusal is returned as an error string.
//! - `setValue(shared, extensionId, value)` replaces the scope's memento state
//!   and sends `ExtHostStorage$acceptValue` (`{ shared, key: extensionId,
//!   value: <raw JSON text> }`) to Cocoon so the ext host's memento cache and
//!   `onDidChangeStorage` listeners observe the write. A failed notification is
//!   logged and does not fail the write.
//! - Refuses a method outside those three by returning `None` (mechanism:
//!   `match` in `Matches::Fn` and `CreateEffect::Fn`).
//! - Refuses a failed bulk read by returning `[]` (mechanism: `match` on
//!   `GetAllStorage` and on the object shape).
//!
//! ## Limits
//!
//! - Does not propagate `GetAllStorage` errors or non-object state;
//!   `Storage.GetItems` reports both as an empty array.
//! - Does not validate keys; a missing key becomes `""`.
//! - Records sync keys locally only: Mountain has no Air transport for the sync
//!   payload, so nothing pushes or pulls the registered keys.
//!
//! Cohesive mechanism: `Matches::Fn` and `CreateEffect::Fn` form one `Try!`
//! domain arm.

#[path = "Storage/Matches.rs"]
pub mod Matches;

#[path = "Storage/CreateEffect.rs"]
pub mod CreateEffect;
