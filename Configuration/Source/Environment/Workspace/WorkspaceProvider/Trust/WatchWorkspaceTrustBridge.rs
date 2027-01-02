//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Trust::WatchWorkspaceTrustBridge: watches `sky://storage/changed` for the stock renderer's trust list and mirrors a decision the renderer took itself into `WorkspaceState`

/// Watches `sky://storage/changed` for the stock renderer's trust list and
/// mirrors a decision the renderer took itself into `WorkspaceState` and
/// global storage, sounding the same extension-host trust notifications a
/// provider-initiated transition does. Registered during `Mountain` setup
/// (after the `AppHandle` exists); the listener lives for the app lifetime.
pub(crate) fn Fn(Environment: Arc<MountainEnvironment>) {
	let Handle = Environment.ApplicationHandle.clone();

	let Watch = Environment.clone();

	let _ = Handle.listen("sky://storage/changed", move |Event| {
		if Event.payload().is_empty() {
			return;
		}

		let Payload = match serde_json::from_str::<Value>(Event.payload()) {
			Ok(Value) => Value,

			Err(_) => return,
		};

		if !IsWorkspaceTrustMemento(
			Payload.get("key").and_then(Value::as_str).unwrap_or(""),
		) {
			return;
		}

		// Only the global scope holds `content.trust.model.key`.
		if Payload.get("scope").and_then(Value::as_str) != Some("global") {
			return;
		}

		if Payload.get("deleted").and_then(Value::as_bool) == Some(true) {
			return;
		}

		let Some(Text) = Payload.get("value").and_then(Value::as_str) else {
			return;
		};

		let Some(Trusted) = WorkspaceTrustBridgeDecision(&Watch, Text) else {
			return;
		};

		let Some(Identifier) =
			Watch.ApplicationState.GetWorkSpaceIdentifier().ok()
		else {
			return;
		};

		let Record = WorkspaceTrustBridgeState()
			.lock()
			.ok()
			.and_then(|Guard| Guard.clone());

		if Record
			.as_ref()
			.map(|(Known, Value)| *Known == Identifier && *Value == Trusted)
			.unwrap_or(false)
		{
			return;
		}

		if let Ok(mut Guard) = WorkspaceTrustBridgeState().lock() {
			*Guard = Some((Identifier, Trusted));
		}

		let Current = Watch.ApplicationState.Workspace.GetTrustStatus();

		if Trusted == Current {
			return;
		}

		let Apply = Watch.clone();

		let AppHandle = Handle.clone();

		tauri::async_runtime::spawn(async move {
			#[cfg(not(feature = "ReactorWorkspaceState"))]
			Apply.ApplicationState.Workspace.SetTrustStatus(Trusted);

			#[cfg(feature = "ReactorWorkspaceState")]
			Apply.ApplicationState.Workspace.SetTrustStatus(Trusted).await;

			PersistWorkspaceTrust(&Apply, Trusted).await;

			let _ = crate::IPC::SkyEmit::LogSkyEmit(
				&AppHandle,
				"sky://workspace/trustChanged",
				serde_json::json!({ "trusted": Trusted }),
			);

			for (Method, Payload) in
				NotifyWorkspaceTrustTransition(Current, Trusted)
			{
				if let Err(Error) =
					Vine::Client::Dispatch::SendNotification::Fn(
						"cocoon-main".to_string(),
						Method,
						Payload,
					)
					.await
				{
					crate::dev_log!(
						"ipc",
						"warn: [SkyEmit] Cocoon notification failed: {:?}",
						Error
					);
				}
			}
		});
	});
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


use tauri::Listener as _;

use super::IsWorkspaceTrustMemento::Fn as IsWorkspaceTrustMemento;

use super::NotifyWorkspaceTrustTransition::Fn as NotifyWorkspaceTrustTransition;

use super::PersistWorkspaceTrust::Fn as PersistWorkspaceTrust;

use super::WorkspaceTrustBridgeDecision::Fn as WorkspaceTrustBridgeDecision;

use super::WorkspaceTrustBridgeState::Fn as WorkspaceTrustBridgeState;
