//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Search::Session::OpenSearchInvocation: registers a fresh session for a reverse-bridged search invocation and returns its numeric session id

/// Registers a fresh session for a reverse-bridged search invocation and
/// returns its numeric session id.
pub(crate) fn Fn(Handle: u64) -> u64 {
	let Session = NextSearchSession.fetch_add(1, AtomicOrdering::Relaxed);

	if let Ok(mut Invocations) = SearchInvocations().lock() {
		Invocations.insert(
			Session.to_string(),
			SearchInvocation {
				Batches: Vec::new(),
				Handle,
				LastBatchAt: Hosted::Time::Now_Millis::Fn(),
			},
		);
	}

	Session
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

use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};

use super::NextSearchSession::Const as NextSearchSession;

use super::SearchInvocation::SessionSearchInvocation as SearchInvocation;

use super::SearchInvocations::Fn as SearchInvocations;
