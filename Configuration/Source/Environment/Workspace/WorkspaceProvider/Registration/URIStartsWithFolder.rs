//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Registration::URIStartsWithFolder: returns true when `Candidate` is `Folder` itself or a URI nested under it

/// Returns true when `Candidate` is `Folder` itself or a URI nested under it.
///
/// Matching by string prefix alone treats `file:///work/app2` as inside
/// `file:///work/app`; requiring a `/` boundary (or an exact match) fixes
/// that. Windows file URIs are compared case-insensitively because drive
/// letters and path casing vary between producers.
pub(crate) fn Fn(Candidate: &Url, Folder: &Url) -> bool {
	if Candidate == Folder {
		return true;
	}

	let Prefix = format!("{}/", Folder.as_str().trim_end_matches('/'));

	if Spatial::Path::Ignore_Case::Const {
		let CandidateCmp = Spatial::Path::Fold_Case::Fn(Candidate.as_str());

		let PrefixCmp = Spatial::Path::Fold_Case::Fn(&Prefix);

		CandidateCmp.starts_with(&*PrefixCmp)
	} else {
		Candidate.as_str().starts_with(&Prefix)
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

use super::super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};
