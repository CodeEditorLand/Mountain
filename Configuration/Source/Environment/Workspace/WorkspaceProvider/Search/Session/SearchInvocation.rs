//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Search::Session::SearchInvocation: leaf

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
use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};
/// One in-flight non-file search-provider invocation whose streamed batches
/// are collected from Mountain's `handleFileMatch`/`handleTextMatch` relay
/// effects.
pub(in crate::Environment::Workspace::WorkspaceProvider) struct Struct {
	/// Provider handle the extension host registered for the scheme.
	pub(in crate::Environment::Workspace::WorkspaceProvider) Handle:u64,

	/// Raw batches delivered by `$handleFileMatch` or `$handleTextMatch`.
	pub(in crate::Environment::Workspace::WorkspaceProvider) Batches:Vec<Value>,

	/// Instant the most recent batch was recorded (for the settle grace).
	pub(in crate::Environment::Workspace::WorkspaceProvider) LastBatchAt:Instant,
}
