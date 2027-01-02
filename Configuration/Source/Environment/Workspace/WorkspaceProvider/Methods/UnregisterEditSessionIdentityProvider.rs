//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Methods::UnregisterEditSessionIdentityProvider: removes the edit-session identity provider registered under `ProviderHandle` from `MainThread.Services.EditSessionIdentityProviders`

impl MountainEnvironment {
	/// Removes the edit-session identity provider registered under
	/// `ProviderHandle` from
	/// `MainThread.Services.EditSessionIdentityProviders`.
	pub(crate) fn UnregisterEditSessionIdentityProvider(
		&self,

		ProviderHandle: u32,
	) -> Option<String> {
		RemoveProviderByHandle(
			&self
				.ApplicationState
				.Feature
				.MainThread
				.Services
				.EditSessionIdentityProviders,
			ProviderHandle,
		)
	}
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

use super::super::super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};

use super::super::super::Registration::RemoveProviderByHandle::Fn as RemoveProviderByHandle;
