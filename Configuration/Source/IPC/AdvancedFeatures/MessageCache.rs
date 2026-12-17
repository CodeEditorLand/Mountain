//! # Mountain::IPC::AdvancedFeatures::MessageCache
//!
//! ## What this is
//!
//! Message cache state: id → `CachedMessage::Struct` table plus hit/miss
//! counters and a derived `cache_size`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::IPC::AdvancedFeatures::CachedMessage;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub cached_messages:HashMap<String, CachedMessage::Struct>,

	pub cache_hits:u64,

	pub cache_misses:u64,

	pub cache_size:usize,
}
