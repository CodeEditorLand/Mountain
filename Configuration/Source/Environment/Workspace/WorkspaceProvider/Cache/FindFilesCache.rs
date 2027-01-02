//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Cache::FindFilesCache: returns the process-wide find-files cache map

/// Returns the process-wide find-files cache map.
///
/// `bbtree::unsync::BBTreeMap` accepts only inline keys and panics on heap
/// keys (`FindFilesCacheKey` holds `Vec<PathBuf>`/`String`), so the map lives
/// behind a `std::sync::Mutex` (the same class fixed in Grove/Cache/Air). The
/// lock is never held across an `.await`.
pub(crate) fn Fn()
-> &'static Mutex<BBTreeMap<FindFilesCacheKey, FindFilesCacheEntry>> {
	static Cache: OnceLock<
		Mutex<BBTreeMap<FindFilesCacheKey, FindFilesCacheEntry>>,
	> = OnceLock::new();

	Cache.get_or_init(|| Mutex::new(BBTreeMap::new()))
}

use std::{path::PathBuf, sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	}, time::{Duration, Instant}};

use bbtree::unsync::BBTreeMap;

use Common::{
	Configuration::{DTO::Overrides, Provider::ConfigurationProvider as _},
	DTO::RuntimeDTO,
	Error::Common as Error_Common,
	LanguageFeature::{DTO::ProviderType, Registry::ContractRegistryTrait as _},
	Storage::Provider::StorageProviderTrait as _,
	Workspace,
	Workspace::{EditApplier::WorkspaceEditApplier as _, Provider::WorkspaceProviderTrait as _},
};

use async_trait::async_trait;

use globset::GlobBuilder;

use ignore::WalkBuilder;

use serde_json::{Value, json};

use tokio::sync::Notify;

use url::Url;

use crate::Environment::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};

use super::FindFilesCacheKey::CacheFindFilesCacheKey as FindFilesCacheKey;

use super::FindFilesCacheEntry::CacheFindFilesCacheEntry as FindFilesCacheEntry;
