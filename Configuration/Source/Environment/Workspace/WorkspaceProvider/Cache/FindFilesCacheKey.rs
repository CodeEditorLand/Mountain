//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Cache::FindFilesCacheKey: leaf

use std::{
	collections::{HashMap, HashSet},
	path::PathBuf,
	sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
	time::{Duration, Instant},
};
use bbtree::unsync::BBTreeMap;
use Common::{
	Configuration::{DTO::Overrides, Provider::Trait as _},
	DTO::Struct,
	Error::Common as Error_Common,
	LanguageFeature::{DTO::ProviderType, Registry::Trait as _},
	Storage::Provider::Trait as _,
	Workspace,
	Workspace::{EditApplier::Trait as _, Provider::Trait as _},
};
use async_trait::async_trait;
use globset::GlobBuilder;
use ignore::WalkBuilder;
use serde_json::{Value, json};
use tokio::sync::Notify;
use url::Url;
use crate::Environment::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};
/// Cache key for one find-files walk.
#[derive(Hash, Eq, PartialEq, PartialOrd, Ord, Clone)]
pub(in crate::Environment::Workspace::WorkspaceProvider) struct Struct {
	/// Resolved walk roots.
	pub(in crate::Environment::Workspace::WorkspaceProvider) Folders:Vec<PathBuf>,

	/// Include glob source.
	pub(in crate::Environment::Workspace::WorkspaceProvider) Include:String,

	/// Optional exclude glob source.
	pub(in crate::Environment::Workspace::WorkspaceProvider) Exclude:Option<String>,

	/// Result cap.
	pub(in crate::Environment::Workspace::WorkspaceProvider) Cap:usize,

	/// Whether ignore files were honoured.
	pub(in crate::Environment::Workspace::WorkspaceProvider) UseIgnoreFiles:bool,

	/// Whether symlinks were followed.
	pub(in crate::Environment::Workspace::WorkspaceProvider) FollowSymlinks:bool,

	/// Optional `base` restriction from a `RelativePattern`.
	pub(in crate::Environment::Workspace::WorkspaceProvider) RestrictBase:Option<String>,
}
