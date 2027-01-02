//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Trust::ApplyWorkspaceTrustBridge: hydrates a trust decision from the stock renderer's `content.trust.model.key` bridge, or Mountain's own `workspace.trust.<id>` key

/// Hydrates a trust decision the stock renderer persisted in
/// `content.trust.model.key` (or, when it holds none, Mountain's own
/// `workspace.trust.<id>` decision) into `WorkspaceState` and returns it.
/// Returns `None` when neither store holds a decision, so the caller keeps its
/// current value. A decision that changes `WorkspaceState` also sounds the
/// extension-host trust notifications a transition sends.
pub(crate) async fn Fn(Environment: &MountainEnvironment) -> Option<bool> {
	let Trusted = MergeWorkspaceTrustBridge(Environment).await?;

	let Current = Environment.ApplicationState.Workspace.GetTrustStatus();

	if Trusted != Current {
		#[cfg(not(feature = "ReactorWorkspaceState"))]
		Environment.ApplicationState.Workspace.SetTrustStatus(Trusted);

		#[cfg(feature = "ReactorWorkspaceState")]
		Environment.ApplicationState.Workspace.SetTrustStatus(Trusted).await;

		for (Method, Payload) in
			NotifyWorkspaceTrustTransition(Current, Trusted)
		{
			match Vine::Client::Dispatch::SendNotification::Fn(
				"cocoon-main".to_string(),
				Method,
				Payload,
			)
			.await
			{
				Ok(()) => {},

				Err(Error) => {
					crate::dev_log!(
						"ipc",
						"warn: [SkyEmit] Cocoon notification failed: {:?}",
						Error
					);
				},
			}
		}
	}

	Some(Trusted)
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


use super::MergeWorkspaceTrustBridge::Fn as MergeWorkspaceTrustBridge;

use super::NotifyWorkspaceTrustTransition::Fn as NotifyWorkspaceTrustTransition;
