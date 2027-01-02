//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Cache::FindFilesCacheKey: cache key for one find-files walk

/// Cache key for one find-files walk.
#[derive(Hash, Eq, PartialEq, PartialOrd, Ord, Clone)]
pub(crate) struct CacheFindFilesCacheKey {
	/// Resolved walk roots.
	pub(crate) Folders: Vec<PathBuf>,

	/// Include glob source.
	pub(crate) Include: String,

	/// Optional exclude glob source.
	pub(crate) Exclude: Option<String>,

	/// Result cap.
	pub(crate) Cap: usize,

	/// Whether ignore files were honoured.
	pub(crate) UseIgnoreFiles: bool,

	/// Whether symlinks were followed.
	pub(crate) FollowSymlinks: bool,

	/// Optional `base` restriction from a `RelativePattern`.
	pub(crate) RestrictBase: Option<String>,
}

use std::{path::PathBuf, sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	}, time::{Duration, Instant}};


use Common::{
	Configuration::{DTO::Overrides, Provider::ConfigurationProvider as _},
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
