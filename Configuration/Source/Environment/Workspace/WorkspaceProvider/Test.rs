//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Test: tests

#[test]
fn FindFiles_Cache_Accepts_Heap_Keys() {
	let Key = FindFilesCacheKey {
		Cap: 10,

		Exclude: None,

		Folders: vec![PathBuf::from("/tmp/land-find-files-cache-test")],

		FollowSymlinks: false,

		Include: "**/*.rs".to_string(),

		RestrictBase: None,

		UseIgnoreFiles: false,
	};

	FindFilesCachePut(
		Key.clone(),
		vec![Url::parse("file:///tmp/land-a.rs").expect("url")],
	);

	assert_eq!(
		FindFilesCacheGet(&Key).map(|Results| Results.len()),
		Some(1),
		"heap-keyed find-files cache must store and read"
	);

	{
		let mut Guard = FindFilesInFlight().lock().expect("inflight lock");

		let _ = Guard.insert(Key.clone(), Arc::new(Notify::new()));

		assert!(Guard.contains_key(&Key));

		let _ = Guard.remove(&Key);
	}

	ClearFindFilesCache();

	assert!(FindFilesCacheGet(&Key).is_none());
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

use super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};

use super::Cache::FindFilesCacheKey::CacheFindFilesCacheKey as FindFilesCacheKey;

use super::Cache::FindFilesCachePut::Fn as FindFilesCachePut;

use super::Cache::FindFilesCacheGet::Fn as FindFilesCacheGet;

use super::Cache::ClearFindFilesCache::Fn as ClearFindFilesCache;

use super::Cache::FindFilesInFlight::Fn as FindFilesInFlight;

	use super::*;
