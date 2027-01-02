//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Trust::ReadWorkspaceTrustBridge: reads the stock renderer's `content.trust.model.key` text from global storage and decides whether it trusts the current workspace

/// Reads the stock renderer's `content.trust.model.key` text from global
/// storage and decides whether it trusts the current workspace. Storage
/// failures are logged and treated as "no bridge decision".
pub(crate) async fn Fn(Environment: &MountainEnvironment) -> Option<bool> {
	let Stored =
		match Environment.GetStorageValue(true, WorkspaceTrustMementoKey).await
		{
			Ok(Some(Stored)) => Stored,

			Ok(None) => return None,

			Err(Error) => {
				dev_log!(
					"workspaces",
					"warn: [WorkspaceProvider] Failed to read bridge trust for '{}': {}",
					WorkspaceTrustMementoKey,
					Error
				);

				return None;
			},
		};

	let Text = match Stored {
		Value::String(Text) => Text,

		_ => return None,
	};

	WorkspaceTrustBridgeDecision(Environment, &Text)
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


use super::WorkspaceTrustMementoKey::Const as WorkspaceTrustMementoKey;

use super::WorkspaceTrustBridgeDecision::Fn as WorkspaceTrustBridgeDecision;
