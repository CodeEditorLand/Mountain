//! # LibraryMountain::ApplicationState::Internal::ExtensionScanner::LoadFromCache::CacheBlob: CacheBlob

/// Top-level cache blob.
#[derive(Debug, Deserialize)]
pub(crate) struct LoadFromCacheCacheBlob {

	/// Cache format version; only `1` is accepted.
	pub(crate) version:u32,

	/// Number of entries recorded when the cache was written.
	pub(crate) count:u32,

	/// Cached extension entries.
	pub(crate) extensions:Vec<CachedEntry>,
}

use std::{path::PathBuf, time::Duration};

use Common::Error::Common as Error_Common;

use serde::Deserialize;

use serde_json::Value;

use crate::{
	ApplicationState::{
		DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
		Internal::ExtensionScanner::LoadFromCache::CachedEntry::LoadFromCacheCachedEntry as CachedEntry,
	},
	dev_log,
};

