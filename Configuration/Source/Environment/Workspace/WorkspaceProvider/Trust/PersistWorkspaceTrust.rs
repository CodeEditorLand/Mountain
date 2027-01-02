//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Trust::PersistWorkspaceTrust: persists an explicit trust decision for the current workspace

/// Persists an explicit trust decision for the current workspace. Storage
/// failures are logged and never fail the caller.
pub(crate) async fn Fn(Environment: &MountainEnvironment, Trusted: bool) {
	let Some(Key) = WorkspaceTrustStorageKey(Environment) else {
		return;
	};

	match Environment
		.UpdateStorageValue(true, Key.clone(), Some(Value::Bool(Trusted)))
		.await
	{
		Ok(()) => {
			dev_log!(
				"workspaces",
				"[WorkspaceProvider] Persisted trust={} for '{}'",
				Trusted,
				Key
			);
		},

		Err(Error) => {
			dev_log!(
				"workspaces",
				"warn: [WorkspaceProvider] Failed to persist trust for '{}': {}",
				Key,
				Error
			);
		},
	}

	// Forward the provider-initiated decision to the stock renderer's trust
	// list so the workbench reads the same answer on its next hydrate.
	if let Ok(Identifier) =
		Environment.ApplicationState.GetWorkSpaceIdentifier()
	{
		let Changed = match WorkspaceTrustBridgeState().lock() {
			Ok(mut Guard) => {
				let Changed = Guard
					.as_ref()
					.map(|(Known, Value)| {
						*Known != Identifier || *Value != Trusted
					})
					.unwrap_or(true);

				if Changed {
					*Guard = Some((Identifier, Trusted));
				}

				Changed
			},

			Err(_) => false,
		};

		if Changed {
			PublishWorkspaceTrustBridge(Environment, Trusted).await;
		}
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

use super::PublishWorkspaceTrustBridge::Fn as PublishWorkspaceTrustBridge;

use super::WorkspaceTrustBridgeState::Fn as WorkspaceTrustBridgeState;

use super::WorkspaceTrustStorageKey::Fn as WorkspaceTrustStorageKey;
