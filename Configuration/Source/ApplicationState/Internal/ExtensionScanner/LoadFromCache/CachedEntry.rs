//! # LibraryMountain::ApplicationState::Internal::ExtensionScanner::LoadFromCache::CachedEntry: CachedEntry

/// One entry in the pre-baked cache file.
#[derive(Debug, Deserialize)]
pub(crate) struct LoadFromCacheCachedEntry {
	/// Extension identifier used as the map key.
	pub(crate) id: String,

	/// Recorded extension path; built-ins are resolved under `ScanPaths`.
	pub(crate) path: String,

	/// True when the entry came from the placed built-in tree; its `path` is
	/// then relative to the extensions root and resolved at load time.
	#[serde(default)]
	pub(crate) builtin: bool,

	/// `Land.ExtensionManifest/1` normalized typed row emitted by Rest. New
	/// cache rows carry only this boundary value.
	#[serde(default)]
	pub(crate) normalized: Option<Value>,

	/// Legacy raw `package.json` manifest value from a cache written before
	/// normalized rows existed; read only for one-time migration through
	/// `Hosted::ExtensionManifest::Parse::Fn`.
	#[serde(default)]
	pub(crate) manifest: Option<Value>,
}

use std::{path::PathBuf, time::Duration};

use Common::Error::Common as Error_Common;
use serde::Deserialize;
use serde_json::Value;

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	dev_log,
};
