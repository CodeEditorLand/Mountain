//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Cache::FindFilesCache: leaf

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

use super::FindFilesCacheKey::Struct as FindFilesCacheKey;
use super::FindFilesCacheEntry::Struct as FindFilesCacheEntry;
/// Returns the process-wide find-files cache map.
///
/// `bbtree::unsync::BBTreeMap` accepts only inline keys and panics on heap
/// keys (`FindFilesCacheKey` holds `Vec<PathBuf>`/`String`), so the map lives
/// behind a `std::sync::Mutex` (the same class fixed in Grove/Cache/Air). The
/// lock is never held across an `.await`.
pub(in crate::Environment::Workspace::WorkspaceProvider) fn Fn()
-> &'static Mutex<BBTreeMap<FindFilesCacheKey, FindFilesCacheEntry>> {
	static Cache:OnceLock<
		Mutex<BBTreeMap<FindFilesCacheKey, FindFilesCacheEntry>>,
	> = OnceLock::new();

	Cache.get_or_init(|| Mutex::new(BBTreeMap::new()))
}
