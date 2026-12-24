//! # LibraryMountain::ApplicationState::Internal::ExtensionScanner::LoadFromCache::CachedEntry: CachedEntry

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;
use Common::Error::Common as Error_Common;
use serde::Deserialize;
use serde_json::Value;
use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO;
use crate::dev_log;

/// One entry in the pre-baked cache file.
#[derive(Debug, Deserialize)]
pub(super) struct Struct {
	/// Extension identifier used as the map key.
	id:String,

	/// Recorded extension path; built-ins are resolved under `ScanPaths`.
	path:String,

	/// True when the entry came from the placed built-in tree; its `path` is
	/// then relative to the extensions root and resolved at load time.
	#[serde(default)]
	builtin:bool,

	/// Raw `package.json` manifest value.
	manifest:Value,
}
