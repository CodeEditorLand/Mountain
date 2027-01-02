//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Methods::ProvideCanonicalURI: sends `ExtHostWorkspace$provideCanonicalUri(uri, targetScheme, token)` to the provider sidecar and records the state transition

impl MountainEnvironment {
	/// Sends `ExtHostWorkspace$provideCanonicalUri(uri, targetScheme, token)`
	/// to the provider sidecar registered for the URI scheme and records the
	/// `registered -> requested -> replied/failed` state transition.
	pub(crate) async fn ProvideCanonicalURI(
		&self,

		URI: &Url,

		TargetScheme: &str,
	) -> Option<Value> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Scheme = URI.scheme();

		let (_, SideCar) =
			ProviderRegistration(&State.CanonicalURIProviders, Scheme)?;

		let Request = json!({
			"targetScheme": TargetScheme,
			"uri": URIComponentsOf(URI),
		});

		SetProviderState(
			&State.CanonicalURIProviders,
			Scheme,
			"requested",
			"lastRequest",
			Request.clone(),
		);

		match Vine::Client::Dispatch::SendRequest::Fn(
			&SideCar,
			"ExtHostWorkspace$provideCanonicalUri".to_string(),
			Request,
			CanonicalURIRequestTimeoutMilliseconds,
		)
		.await
		{
			Ok(Reply) if Reply.is_null() => {
				SetProviderState(
					&State.CanonicalURIProviders,
					Scheme,
					"replied",
					"canonicalUri",
					Value::Null,
				);

				None
			},

			Ok(Reply) => {
				SetProviderState(
					&State.CanonicalURIProviders,
					Scheme,
					"replied",
					"canonicalUri",
					Reply.clone(),
				);

				Some(Reply)
			},

			Err(Error) => {
				dev_log!(
					"workspaces",
					"warn: [WorkspaceProvider] \
					 ExtHostWorkspace$provideCanonicalUri failed for {}: {}",
					URI,
					Error
				);

				SetProviderState(
					&State.CanonicalURIProviders,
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

use super::super::super::Operations::CanonicalURIRequestTimeoutMilliseconds::Const as CanonicalURIRequestTimeoutMilliseconds;
