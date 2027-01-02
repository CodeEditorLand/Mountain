//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Trust::LoadPersistedWorkspaceTrust: reads the persisted trust decision for the current workspace from Mountain's own `workspace.trust.<workspaceIdentifier>` key

/// Reads the persisted trust decision for the current workspace from
/// Mountain's own `workspace.trust.<workspaceIdentifier>` key, if one was
/// stored. `MergeWorkspaceTrustBridge` consults the stock renderer's
/// `content.trust.model.key` list (`ReadWorkspaceTrustBridge`) before this
/// key. Storage failures are logged and treated as "no decision".
pub(crate) async fn Fn(Environment: &MountainEnvironment) -> Option<bool> {
	let Key = WorkspaceTrustStorageKey(Environment)?;

	match Environment.GetStorageValue(true, &Key).await {
		Ok(Some(Value::Bool(Trusted))) => Some(Trusted),

		Ok(_) => None,

		Err(Error) => {
			dev_log!(
				"workspaces",
				"warn: [WorkspaceProvider] Failed to read persisted trust \
				 for '{}': {}",
				Key,
				Error
			);

			None
		},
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

use super::super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};

use super::WorkspaceTrustStorageKey::Fn as WorkspaceTrustStorageKey;
