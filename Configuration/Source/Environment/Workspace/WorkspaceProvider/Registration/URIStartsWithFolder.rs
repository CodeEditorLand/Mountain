//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Registration::URIStartsWithFolder: leaf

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
use super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};
/// Returns true when `Candidate` is `Folder` itself or a URI nested under it.
///
/// Matching by string prefix alone treats `file:///work/app2` as inside
/// `file:///work/app`; requiring a `/` boundary (or an exact match) fixes
/// that. Windows file URIs are compared case-insensitively because drive
/// letters and path casing vary between producers.
pub(in crate::Environment::Workspace::WorkspaceProvider) fn Fn(Candidate:&Url, Folder:&Url) -> bool {
	if Candidate == Folder {
		return true;
	}

	let FolderText = Folder.as_str().trim_end_matches('/');

	let Prefix = format!("{}/", FolderText);

	if cfg!(windows) {
		Candidate.as_str().to_lowercase().starts_with(&Prefix.to_lowercase())
	} else {
		Candidate.as_str().starts_with(&Prefix)
	}
}
