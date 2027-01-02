//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Search::Session::SearchInvocations: process-wide table of active search invocations keyed by the numeric ext-host session identifier

/// Returns the process-wide table of active search invocations keyed by the
/// numeric session identifier passed to the ext host's `$provide*` method.
pub(crate) fn Fn() -> &'static Mutex<BBTreeMap<String, SearchInvocation>> {
	static Invocations: OnceLock<Mutex<BBTreeMap<String, SearchInvocation>>> =
		OnceLock::new();

	Invocations.get_or_init(|| Mutex::new(BBTreeMap::new()))
}

use std::{path::PathBuf, sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	}, time::{Duration, Instant}};

use bbtree::unsync::BBTreeMap;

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

use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};

use super::SearchInvocation::SessionSearchInvocation as SearchInvocation;
