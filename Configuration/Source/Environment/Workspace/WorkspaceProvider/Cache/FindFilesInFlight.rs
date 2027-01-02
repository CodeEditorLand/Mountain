//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Cache::FindFilesInFlight: single-flight registry: keys with a walk in progress share one `Notify` so concurrent callers await the same walk instead of duplicating it

/// Single-flight registry: keys with a walk currently in progress
/// share the same `Notify` so concurrent callers awaiting the same
/// `(folders, include, exclude, cap, flags)` don't each kick off
/// their own filesystem walk.
///
/// Because: a prior session logged 1023 `findFiles` calls during one
/// extension boot with a ~67% cache hit rate; the misses fired before the
/// first walker for a given key populated the cache, so each re-walked the
/// same tree. The leader walks once, followers await and read the cache.
pub(crate) fn Fn() -> &'static Mutex<BBTreeMap<FindFilesCacheKey, Arc<Notify>>>
{
	static InFlight: OnceLock<
		Mutex<BBTreeMap<FindFilesCacheKey, Arc<Notify>>>,
	> = OnceLock::new();

	InFlight.get_or_init(|| Mutex::new(BBTreeMap::new()))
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
