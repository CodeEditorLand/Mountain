//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Registration::URIComponentsOf: builds the vanilla `URIComponents` record for `URI` (no leading `?`/`#` on query/fragment), which `URI.revive` accepts on the ext-host side

/// Builds the vanilla `URIComponents` record for `URI` (no leading `?`/`#` on
/// query/fragment), which `URI.revive` accepts on the ext-host side.
pub(crate) fn Fn(URI: &Url) -> Value {
	let RawAuthority = URI.authority();

	json!({
		"$mid": 1,
		"authority": (match RawAuthority.rsplit_once('@') {
		Some((_, Host)) => Host,

		None => RawAuthority,
	}),
		"fragment": URI.fragment().unwrap_or(""),
		"path": URI.path(),
		"query": URI.query().unwrap_or(""),
		"scheme": URI.scheme(),
	})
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
