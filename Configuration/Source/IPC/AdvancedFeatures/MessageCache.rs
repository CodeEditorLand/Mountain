//! # LibraryMountain::IPC::AdvancedFeatures::MessageCache
//!
//! ## Contract
//!
//! - `Struct`: message cache state, an id-to-`CachedMessage` table with
//!   `cache_hits`, `cache_misses` and a `cache_size` kept in step with the
//!   table length by `Features`.
//!
//! ## Limits
//!
//! - Expiry is not enforced here; `Features::CleanupCache` drops stale entries.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::IPC::AdvancedFeatures::CachedMessage;

/// Message cache contents and counters.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {

	/// Cached entries keyed by message id.
	pub cached_messages:HashMap<String, CachedMessage::Struct>,

	/// Number of lookups that found an entry.
	pub cache_hits:u64,

	/// Number of lookups that missed.
	pub cache_misses:u64,

	/// Entry count mirror of `cached_messages.len()`.
	pub cache_size:usize,
}
