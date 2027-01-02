//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Trust::MergeWorkspaceTrustBridge: the renderer-backed decision for the current workspace, if any: the stock `content.trust.model.key` bridge first

/// The renderer-backed decision for the current workspace, if any: the stock
/// `content.trust.model.key` bridge first, then Mountain's own
/// `workspace.trust.<workspaceIdentifier>` decision. `None` when neither store
/// holds one.
pub(crate) async fn Fn(Environment: &MountainEnvironment) -> Option<bool> {
	if let Some(Trusted) = ReadWorkspaceTrustBridge(Environment).await {
		return Some(Trusted);
	}

	LoadPersistedWorkspaceTrust(Environment).await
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


use super::LoadPersistedWorkspaceTrust::Fn as LoadPersistedWorkspaceTrust;

use super::ReadWorkspaceTrustBridge::Fn as ReadWorkspaceTrustBridge;
