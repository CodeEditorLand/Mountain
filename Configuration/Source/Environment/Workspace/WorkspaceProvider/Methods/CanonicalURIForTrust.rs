//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Methods::CanonicalURIForTrust: resolves `URI` through the canonical-URI provider registered for its scheme

impl MountainEnvironment {
	/// Resolves `URI` through the canonical-URI provider registered for its
	/// scheme; returns `URI` unchanged when no provider exists or the reverse
	/// call fails. Plain `file` URIs are never resolved.
	pub(crate) async fn CanonicalURIForTrust(&self, URI: &Url) -> Url {
		if URI.scheme() == "file"
			|| ProviderRegistration(
				&(&self.ApplicationState.Feature.MainThread.Services)
					.CanonicalURIProviders,
				URI.scheme(),
			)
			.is_none()
		{
			return URI.clone();
		}

		match self.ProvideCanonicalURI(URI, URI.scheme()).await {
			Some(Reply) => {
				match URLFromCanonicalValue(&Reply) {
					Some(Canonical) => Canonical,

					None => URI.clone(),
				}
			},

			None => URI.clone(),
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

use super::super::super::Registration::URLFromCanonicalValue::Fn as URLFromCanonicalValue;
