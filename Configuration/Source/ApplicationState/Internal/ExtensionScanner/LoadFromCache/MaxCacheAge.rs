//! # LibraryMountain::ApplicationState::Internal::ExtensionScanner::LoadFromCache::MaxCacheAge: MaxCacheAge

/// Maximum cache age for dev/repo runs (binary sits next to the cache file).
/// 24 hours: extensions don't change between builds; the build always
/// regenerates the cache, so 10 min was too tight for normal dev workflows.
pub(crate) const Const:Duration = Duration::from_secs(86_400);

use std::{path::PathBuf, time::Duration};

use Common::Error::Common as Error_Common;

use serde::Deserialize;

use serde_json::Value;

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	dev_log,
};

