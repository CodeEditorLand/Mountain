//! # LibraryMountain::ApplicationState::Internal::ExtensionScanner::LoadFromCache::CacheBlob: CacheBlob

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;
use Common::Error::Common as Error_Common;
use serde::Deserialize;
use serde_json::Value;
use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO;
use crate::dev_log;
use crate::ApplicationState::Internal::ExtensionScanner::LoadFromCache::CachedEntry::Struct as CachedEntry;

/// Top-level cache blob.
#[derive(Debug, Deserialize)]
pub(super) struct Struct {
	/// Cache format version; only `1` is accepted.
	version:u32,

	/// Number of entries recorded when the cache was written.
	count:u32,

	/// Cached extension entries.
	extensions:Vec<CachedEntry>,
}
