//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Cache::FindFilesCachePut: insert into the cache with simple bounded-size eviction

/// Insert into the cache with simple bounded-size eviction. When the
/// table reaches capacity it first drops expired entries, then if still at
/// capacity drops half the remaining entries in scan order; this avoids
/// tracking access order per entry while keeping memory bounded under
/// sustained workbench traffic.
pub(crate) fn Fn(Key: FindFilesCacheKey, Result: Vec<Url>) {
	let Ok(mut Cache) = FindFilesCache().lock() else {
		return;
	};

	let Now = Hosted::Time::Now_Millis::Fn();

	if Cache.len() >= FindFilesCacheCapacity {
		let Cutoff = Now.saturating_sub(FindFilesCacheTTL.as_millis() as u64);

		*Cache = std::mem::take(&mut *Cache)
			.into_iter()
			.filter(|(_, V)| V.StoredAt > Cutoff)
			.collect();

		if Cache.len() >= FindFilesCacheCapacity {
			let DropCount = Cache.len() / 2;

			let DropKeys: Vec<FindFilesCacheKey> =
				Cache.keys().take(DropCount).cloned().collect();

			for K in DropKeys {
				Cache.remove(&K);
			}
		}
	}

	let _ = Cache.insert(Key, FindFilesCacheEntry { Result, StoredAt: Now });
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

use super::super::State::FindFilesCacheCapacity::Const as FindFilesCacheCapacity;

use super::super::State::FindFilesCacheKey::CacheFindFilesCacheKey as FindFilesCacheKey;

use super::super::State::FindFilesCacheEntry::CacheFindFilesCacheEntry as FindFilesCacheEntry;

use super::super::State::FindFilesCache::Fn as FindFilesCache;
