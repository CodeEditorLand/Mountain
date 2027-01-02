//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Cache::FindFilesCacheGet: returns a cached result when present and not older than `FindFilesCacheTTL`

/// Returns a cached result when present and not older than
/// `FindFilesCacheTTL`.
pub(crate) fn Fn(Key: &FindFilesCacheKey) -> Option<Vec<Url>> {
	FindFilesCache().lock().ok()?.get(Key).and_then(|Entry| {
		(Hosted::Time::Now_Millis::Fn().saturating_sub(Entry.StoredAt)
			<= FindFilesCacheTTL.as_millis() as u64)
			.then(|| Entry.Result.clone())
	})
}

use std::{path::PathBuf, sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	}, time::{Duration, Instant}};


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

use super::super::State::FindFilesCacheTTL::Const as FindFilesCacheTTL;

use super::super::State::FindFilesCacheKey::CacheFindFilesCacheKey as FindFilesCacheKey;

use super::super::State::FindFilesCache::Fn as FindFilesCache;
