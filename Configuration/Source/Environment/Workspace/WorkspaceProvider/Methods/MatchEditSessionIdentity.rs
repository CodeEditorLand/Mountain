//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Methods::MatchEditSessionIdentity: sends `ExtHostWorkspace$provideEditSessionIdentityMatch(workspaceFolder, identity1, identity2, token)` and records `matched`/`failed`

impl MountainEnvironment {
	/// Sends `ExtHostWorkspace$provideEditSessionIdentityMatch(workspaceFolder,
	/// identity1, identity2, token)` and records `matched`/`failed`.
	pub(crate) async fn MatchEditSessionIdentity(
		&self,

		Folder: &Url,

		Identity1: &str,

		Identity2: &str,
	) -> Option<Value> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Scheme = Folder.scheme();

		let (_, SideCar) =
			ProviderRegistration(&State.EditSessionIdentityProviders, Scheme)?;

		let Request = json!({
			"identity1": Identity1,
			"identity2": Identity2,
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
			"ExtHostWorkspace$provideEditSessionIdentityMatch".to_string(),
			Request,
			EditSessionIdentityRequestTimeoutMilliseconds,
		)
		.await
		{
			Ok(Reply) if Reply.is_null() => {
				SetProviderState(
					&State.EditSessionIdentityProviders,
					Scheme,
					"matched",
					"lastMatch",
					Value::Null,
				);

				None
			},

			Ok(Reply) => {
				SetProviderState(
					&State.EditSessionIdentityProviders,
					Scheme,
					"matched",
					"lastMatch",
					Reply.clone(),
				);

				Some(Reply)
			},

			Err(Error) => {
				dev_log!(
					"workspaces",
					"warn: [WorkspaceProvider] \
					 ExtHostWorkspace$provideEditSessionIdentityMatch failed for {}: {}",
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

				None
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

use super::super::super::Operations::EditSessionIdentityRequestTimeoutMilliseconds::Const as EditSessionIdentityRequestTimeoutMilliseconds;
