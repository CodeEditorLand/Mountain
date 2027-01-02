//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Registration::RemoveProviderByHandle: removes the provider registered under `ProviderHandle` from `Registry` and returns its scheme

/// Removes the provider registered under `ProviderHandle` from `Registry` and
/// returns its scheme.
pub(crate) fn Fn(
	Registry:&crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::CoreRegistryRowType,

	ProviderHandle: u32,
) -> Option<String> {
	for Scheme in Registry.Keys() {
		let Matches = Registry
			.Get(&Scheme)
			.and_then(|Entry| Entry.get("handle").and_then(Value::as_u64))
			== Some(u64::from(ProviderHandle));

		if Matches {
			crate::MainThreadWriteSync!(Registry, Remove(&Scheme));

			return Some(Scheme);
		}
	}

	None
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

use super::super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};
