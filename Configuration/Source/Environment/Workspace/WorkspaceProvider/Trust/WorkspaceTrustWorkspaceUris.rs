//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Trust::WorkspaceTrustWorkspaceUris: the URIs the stock renderer's `getWorkspaceUris()` trusts as one decision: every workspace folder URI and, when present

/// The URIs the stock renderer's `getWorkspaceUris()` trusts as one decision:
/// every workspace folder URI and, when present, the saved workspace
/// configuration file URI. Empty when no workspace is open.
pub(crate) fn Fn(Environment: &MountainEnvironment) -> Vec<String> {
	let mut Out: Vec<String> = Environment
		.ApplicationState
		.Workspace
		.GetWorkSpaceFolders()
		.iter()
		.map(|Folder| Folder.URI.to_string())
		.collect();

	if let Some(Path) =
		Environment.ApplicationState.Workspace.GetConfigurationPath()
	{
		if let Ok(URI) = url::Url::from_file_path(&Path) {
			Out.push(URI.to_string());
		}
	}

	Out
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

use super::ReadWorkspaceTrustBridge::Fn as ReadWorkspaceTrustBridge;
