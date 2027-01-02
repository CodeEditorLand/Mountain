//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Search::Queries::SearchFolderComponents: serialises one folder URI as VS Code's `URIComponents` with the `$mid: 1` marker so `ExtHostSearch.reviveQuery` revives it into a real `URI`

/// Serialises one folder URI as VS Code's `URIComponents` with the `$mid: 1`
/// marker so `ExtHostSearch.reviveQuery` revives it into a real `URI`.
pub(crate) fn Fn(Folder: &Url) -> Value {
	json!({
		"$mid": 1,
		"authority": Folder.authority(),
		"fragment": Folder.fragment().unwrap_or(""),
		"path": Folder.path(),
		"query": Folder.query().unwrap_or(""),
		"scheme": Folder.scheme(),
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

use super::super::super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};
