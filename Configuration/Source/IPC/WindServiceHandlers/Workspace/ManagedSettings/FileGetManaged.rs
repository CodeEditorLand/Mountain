//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::FileGetManaged: normalized managed settings
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: handles wire method
//!   `fileManagedSettings:getManagedSettings`; reads the raw
//!   `managed-settings.json` object through `FileGetRaw` and returns its
//!   normalized dot-key bag (`Normalize::Entry::Managed::Fn`).
//! - Refuses an absent, malformed, oversized or non-object file by yielding
//!   `{}` (mechanism: `FileGetRaw` returns `{}` and `Managed` keeps it).
//!
//! ## Limits
//!
//! - The `?` propagates a `FileGetRaw` error, though the current `FileGetRaw`
//!   never returns one.
//! - The file is read on every call; there is no cache.

/// Returns the normalized dot-key bag of the managed settings file.
///
/// # Errors
///
/// Returns an error only when `FileGetRaw` returns one; the current
/// implementation never does.
pub async fn Fn() -> Result<Value, String> {

	let Raw = FileGetRaw::Fn().await?;

	Ok(Normalize::Entry::Managed::Fn(&Raw))
}

use serde_json::Value;

use super::{FileGetRaw, Normalize};
