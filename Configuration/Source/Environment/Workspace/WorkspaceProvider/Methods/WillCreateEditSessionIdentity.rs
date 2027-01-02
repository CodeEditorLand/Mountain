//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Methods::WillCreateEditSessionIdentity: sends `ExtHostWorkspace$onWillCreateEditSessionIdentity(workspaceFolder, token, timeout)` and records `replied`/`failed`

impl MountainEnvironment {
	/// Sends `ExtHostWorkspace$onWillCreateEditSessionIdentity(workspaceFolder,
	/// token, timeout)` and records `replied`/`failed`; returns whether the
	/// ext host acknowledged the participant event.
	pub(crate) async fn WillCreateEditSessionIdentity(
		&self,

		Folder: &Url,

		TimeoutMilliseconds: u64,
	) -> bool {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Scheme = Folder.scheme();

		let Some((_, SideCar)) =
			ProviderRegistration(&State.EditSessionIdentityProviders, Scheme)
		else {
			return false;
		};

		let Timeout = if TimeoutMilliseconds == 0 {
			DefaultEditSessionIdentityTimeoutMilliseconds
		} else {
			TimeoutMilliseconds
		};

		let Request = json!({
			"timeout": Timeout,
			"workspaceFolder": URIComponentsOf(Folder),
		});

		SetProviderState(
			&State.EditSessionIdentityProviders,
			Scheme,
			"requested",
			"lastRequest",
			Request.clone(),
		);

		match Vine::Client::Dispatch::SendRequest::Fn(
			&SideCar,
			"ExtHostWorkspace$onWillCreateEditSessionIdentity".to_string(),
			Request,
			Timeout
				.saturating_add(EditSessionIdentityTransportGraceMilliseconds),
		)
		.await
		{
			Ok(_) => {
				SetProviderState(
					&State.EditSessionIdentityProviders,
					Scheme,
					"replied",
					"lastWillCreate",
					json!(true),
				);

				true
			},

			Err(Error) => {
				dev_log!(
					"workspaces",
					"warn: [WorkspaceProvider] \
					 ExtHostWorkspace$onWillCreateEditSessionIdentity failed for {}: {}",
					Folder,
					Error
				);

				SetProviderState(
					&State.EditSessionIdentityProviders,
					Scheme,
					"failed",
					"lastError",
					json!(Error.to_string()),
				);

				false
			},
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

use super::super::super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};

use super::super::super::Registration::ProviderRegistration::Fn as ProviderRegistration;

use super::super::super::Registration::URIComponentsOf::Fn as URIComponentsOf;

use super::super::super::Registration::SetProviderState::Fn as SetProviderState;

use super::super::super::Operations::DefaultEditSessionIdentityTimeoutMilliseconds::Const as DefaultEditSessionIdentityTimeoutMilliseconds;

use super::super::super::Operations::EditSessionIdentityTransportGraceMilliseconds::Const as EditSessionIdentityTransportGraceMilliseconds;
