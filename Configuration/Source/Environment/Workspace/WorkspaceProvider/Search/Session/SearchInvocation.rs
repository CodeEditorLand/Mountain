//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Search::Session::SearchInvocation: one in-flight non-file search-provider invocation whose streamed batches come from Mountain's `handleFileMatch`/`handleTextMatch` relays

/// One in-flight non-file search-provider invocation whose streamed batches
/// are collected from Mountain's `handleFileMatch`/`handleTextMatch` relay
/// effects.
pub(crate) struct SessionSearchInvocation {
	/// Provider handle the extension host registered for the scheme.
	pub(crate) Handle: u64,

	/// Raw batches delivered by `$handleFileMatch` or `$handleTextMatch`.
	pub(crate) Batches: Vec<Value>,

	/// Wall-clock epoch milliseconds when the most recent batch was recorded
	/// (for the settle grace).
	pub(crate) LastBatchAt: u64,
}

use std::{path::PathBuf, sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	}, time::{Duration, Instant}};


use Common::{
	Configuration::{DTO::Overrides, Provider::ConfigurationProvider as _},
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

use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};
