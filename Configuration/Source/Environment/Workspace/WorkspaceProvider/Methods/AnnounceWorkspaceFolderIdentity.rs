//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Methods::AnnounceWorkspaceFolderIdentity: runs the edit-session identity creation path for one added workspace folder through its participant sequence

impl MountainEnvironment {
	/// Runs the edit-session identity creation path for one added workspace
	/// folder: `$onWillCreateEditSessionIdentity` participants, then
	/// `$getEditSessionIdentifier`, then `$provideEditSessionIdentityMatch`
	/// against every different identity already recorded for another folder of
	/// the same scheme. Best-effort; no-op when no identity provider is
	/// registered for the folder scheme.
	pub(crate) async fn AnnounceWorkspaceFolderIdentity(&self, Folder: &Url) {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if ProviderRegistration(
			&State.EditSessionIdentityProviders,
			Folder.scheme(),
		)
		.is_none()
		{
			return;
		}

		let _ = self
			.WillCreateEditSessionIdentity(
				Folder,
				DefaultEditSessionIdentityTimeoutMilliseconds,
			)
			.await;

		let Previous = State
			.EditSessionIdentityProviders
			.Get(Folder.scheme())
			.and_then(|Entry| Entry.get("identities").cloned())
			.and_then(|Value| Value.as_object().cloned())
			.and_then(|Identities| {
				Identities
					.get(Folder.as_str())
					.and_then(Value::as_str)
					.filter(|Text| !Text.is_empty())
					.map(str::to_string)
			});

		let Some(Identity) = self.GetEditSessionIdentifier(Folder).await else {
			return;
		};

		if let Some(PreviousIdentity) = Previous {
			if PreviousIdentity != Identity {
				let _ = self
					.MatchEditSessionIdentity(
						Folder,
						&Identity,
						&PreviousIdentity,
					)
					.await;
			}
		}

		let Known: Vec<(String, String)> = State
			.EditSessionIdentityProviders
			.Get(Folder.scheme())
			.and_then(|Entry| Entry.get("identities").cloned())
			.and_then(|Value| Value.as_object().cloned())
			.map(|Identities| {
				Identities
					.into_iter()
					.filter_map(|(FolderURI, Identity)| {
						Identity
							.as_str()
							.filter(|Text| !Text.is_empty())
							.map(|Text| (FolderURI, Text.to_string()))
					})
					.collect()
			})
			.unwrap_or_default();

		for (OtherFolder, OtherIdentity) in Known {
			if OtherFolder == Folder.as_str() || OtherIdentity == Identity {
				continue;
			}

			let _ = self
				.MatchEditSessionIdentity(Folder, &Identity, &OtherIdentity)
				.await;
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

use super::super::super::Operations::DefaultEditSessionIdentityTimeoutMilliseconds::Const as DefaultEditSessionIdentityTimeoutMilliseconds;
