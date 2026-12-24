//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Methods::CanonicalUriForTrust: leaf

use std::{
	collections::{HashMap, HashSet},
	path::PathBuf,
	sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
	time::{Duration, Instant},
};
use bbtree::unsync::BBTreeMap;
use Common::{
	Configuration::{DTO::Overrides, Provider::Trait as _},
	DTO::Struct,
	Error::Common as Error_Common,
	LanguageFeature::{DTO::ProviderType, Registry::Trait as _},
	Storage::Provider::Trait as _,
	Workspace,
	Workspace::{EditApplier::Trait as _, Provider::Trait as _},
};
use async_trait::async_trait;
use globset::GlobBuilder;
use ignore::WalkBuilder;
use serde_json::{Value, json};
use tokio::sync::Notify;
use url::Url;
use super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};

use super::super::super::Registration::ProviderRegistration::Fn as ProviderRegistration;
use super::super::super::Registration::UrlFromCanonicalValue::Fn as UrlFromCanonicalValue;
impl MountainEnvironment {
/// Resolves `URI` through the canonical-URI provider registered for its
	/// scheme; returns `URI` unchanged when no provider exists or the reverse
	/// call fails. Plain `file` URIs are never resolved.
	pub(in crate::Environment::Workspace::WorkspaceProvider) async fn CanonicalUriForTrust(&self, URI:&Url) -> Url {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if URI.scheme() == "file"
			|| ProviderRegistration(&State.CanonicalUriProviders, URI.scheme())
				.is_none()
		{
			return URI.clone();
		}

		match self.ProvideCanonicalUri(URI, URI.scheme()).await {
			Some(Reply) => {
				match UrlFromCanonicalValue(&Reply) {
					Some(Canonical) => Canonical,

					None => URI.clone(),
				}
			},

			None => URI.clone(),
		}
	}
}
