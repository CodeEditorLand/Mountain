//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::LocalData: local version data
//!
//! ## Contract
//!
//! - The local version record lives at `<FiddeeRoot>/sync/local.json` through
//!   the shared `Hosted::Persistence::Store` owner with schema
//!   `land-sync-local`. Its fields are `resources`: resource key -> `{ content,
//!   uri }`.
//! - `Path::Fn() -> PathBuf`: the local-version record path.
//! - `Load::Fn() -> serde_json::Map<String, Value>`: reads `resources`.
//! - `Record::Fn(Key, Uri, Content)`: stores one resource entry through
//!   `Store::Modify`, both by key and by URI so `Content::Fn` resolves content
//!   from `resolveContent`'s URI.
//! - `Content::Fn(Uri) -> Option<String>`: resolves the stored content for one
//!   resource URI (by URI key, or by path basename key).
//! - `Clear::Fn()`: removes every local resource entry.
//! - `ReadTarget::Fn(Uri) -> Result<Value, String>`: reads a JSON document at
//!   the URI path (used by `extractActivityData`).
//! - `WriteTarget::Fn(Uri, Document) -> Result<(), String>`: writes a JSON
//!   document at the URI path through `Hosted::File::Writes::WriteAtomic`.
//! - `LocalPath::Fn(Uri) -> Result<PathBuf, String>`: a local path from a
//!   `file:`/`fiddee:` URI; a non-local URI is refused.
//! - `Open::Fn() -> Result<Hosted::Persistence::Store::Store, String>`: opens
//!   the local-version record.
//!
//! ## Limits
//!
//! - `ReadTarget`/`WriteTarget` operate on local paths only; a non-file URI is
//!   refused.
//! - The local-version file is not the store; it is the renderer backup
//!   representation `hasLocalData`/`resolveContent`/`resetLocal` read.

pub mod Path;

pub mod Load;

pub mod Open;

pub mod Record;

pub mod Content;

pub mod Clear;

pub mod ReadTarget;

pub mod WriteTarget;

pub mod LocalPath;

use serde_json::{Value, json};
