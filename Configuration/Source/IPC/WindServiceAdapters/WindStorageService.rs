//! # LibraryMountain::IPC::WindServiceAdapters::WindStorageService: storage adapter
//!
//! ## Contract
//!
//! - `new(provider:Arc<dyn Storage::Provider::Trait>) -> Self`: stores the
//!   injected storage provider.
//! - `get(key:String) -> Result<serde_json::Value, String>`: reads `key` from
//!   workspace scope (`IsGlobalScope = false`).
//! - `set(key:String, value:serde_json::Value) -> Result<(), String>`: writes
//!   `key` in workspace scope.
//! - Refuses a missing key with `"Storage key not found"` and provider failures
//!   as stringified errors (mechanism: `Result` / `ok_or_else` / `map_err`).
//!
//! ## Limits
//!
//! - Operates only in workspace scope; no global-scope operations.
//! - Does not enumerate keys or validate key names.

pub mod New;

pub mod Get;

pub mod Set;

/// Wind-shaped storage service backed by a storage provider.
pub struct WindServiceAdaptersWindStorageService {

	/// Storage provider used for workspace-scope reads and writes.
	pub(in crate::IPC::WindServiceAdapters) provider:
		Arc<dyn Storage::Provider::StorageProviderTrait>,
}

use std::sync::Arc;

use Common::{
	Error::Common as Error_Common,
	Storage,
	Storage::Provider::StorageProviderTrait as _,
};
