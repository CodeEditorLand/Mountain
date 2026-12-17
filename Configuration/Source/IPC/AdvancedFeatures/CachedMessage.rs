//! # Mountain::IPC::AdvancedFeatures::CachedMessage: TTL cache entry
//!
//! ## What this is
//!
//! Single TTL-bound cache entry: JSON payload, insertion timestamp (UNIX
//! seconds) and time-to-live in seconds.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the cache owns
//!   expiry.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub data:serde_json::Value,

	pub timestamp:u64,

	pub ttl:u64,
}
