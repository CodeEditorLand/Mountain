//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Methods::GetEditSessionIdentifier: sends `ExtHostWorkspace$getEditSessionIdentifier(workspaceFolder, token)` to the identity provider sidecar registered for the folder scheme

impl MountainEnvironment {
	/// Sends `ExtHostWorkspace$getEditSessionIdentifier(workspaceFolder,
	/// token)` to the identity provider sidecar registered for the folder
	/// scheme, records the reply and stores the identity per folder URI.
	pub(crate) async fn GetEditSessionIdentifier(
		&self,

		Folder: &Url,
	) -> Option<String> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Scheme = Folder.scheme();

		let (_, SideCar) =
			ProviderRegistration(&State.EditSessionIdentityProviders, Scheme)?;

		let Request = json!({ "workspaceFolder": URIComponentsOf(Folder) });

		SetProviderState(
			&State.EditSessionIdentityProviders,
			Scheme,
			"requested",
			"lastRequest",
			Request.clone(),
		);

		match Vine::Client::Dispatch::SendRequest::Fn(
			&SideCar,
			"ExtHostWorkspace$getEditSessionIdentifier".to_string(),
			Request,
			EditSessionIdentityRequestTimeoutMilliseconds,
		)
		.await
		{
			Ok(Reply) => {
				let Identity = Reply
					.as_str()
					.filter(|Text| !Text.is_empty())
					.map(str::to_string);

				let IdentityValue = json!(Identity.clone());

				// The reactor command closure owns its captures; `Folder` is a
				// borrowed `&Url`, so clone the owned `Url` for the closure.
				let FolderForUpdate = (*Folder).clone();

				let _ = crate::MainThreadWrite!(
					State.EditSessionIdentityProviders,
					UpdateEntry(Scheme, move |Entry| {
						Entry.insert("state".to_string(), json!("replied"));

						Entry.insert(
							"lastIdentity".to_string(),
							IdentityValue.clone(),
						);

						match Entry
							.get_mut("identities")
							.and_then(Value::as_object_mut)
						{
							Some(Identities) => {
								Identities.insert(
									FolderForUpdate.as_str().to_string(),
									IdentityValue,
								);
							},

							None => {
								let mut Identities = serde_json::Map::new();

								Identities.insert(
									FolderForUpdate.as_str().to_string(),
									IdentityValue,
								);

								Entry.insert(
									"identities".to_string(),
									Value::Object(Identities),
								);
							},
						}
					},)
				);

				Identity
			},

			Err(Error) => {
				dev_log!(
					"workspaces",
					"warn: [WorkspaceProvider] \
					 ExtHostWorkspace$getEditSessionIdentifier failed for {}: {}",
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
