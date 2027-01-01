//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::StoreRecord: sync store opener
//!
//! ## Contract
//!
//! - `Open::Fn() -> Result<Hosted::Persistence::Store::Store, String>`: opens the
//!   one Land sync store record at `StoreRoot::Fn::Fn()` with schema
//!   `StoreRoot::Schema::Const` (`land-sync-store`). The shared
//!   `Hosted::Persistence::Store` owns the versioned envelope, schema
//!   validation, the per-path gate and the atomic write; this module adds no
//!   lock of its own.
//! - `MUST` reject an `http`/`https` store root with
//!   `StoreRoot::RefuseHttp::Fn` before opening, so an advertised remote store
//!   URL is never treated as a local directory (mechanism: the `starts_with`
//!   guard).
//! - `Load::Fn() -> serde_json::Map<String, Value>`: reads the store record
//!   entries, an empty map when the record does not exist or is unreadable.
//!
//! ## Limits
//!
//! - One record for the whole store; a second process writing the same
//!   directory relies on the owner's per-path gate only in-process.

pub mod Open;

pub mod Load;

use serde_json::Value;
