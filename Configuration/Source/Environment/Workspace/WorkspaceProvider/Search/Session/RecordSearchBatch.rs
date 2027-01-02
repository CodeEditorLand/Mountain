//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Search::Session::RecordSearchBatch: records one streamed `$handleFileMatch`/`$handleTextMatch` batch for the active invocation identified by `[handle, session, data]`

/// Records one streamed `$handleFileMatch`/`$handleTextMatch` batch for the
/// active invocation identified by the positional `[handle, session, data]`
/// parameters Mountain's Track effect receives from Cocoon's Relay.
///
/// Batches for a session that is not active (or whose handle differs) are
/// ignored so a late callback cannot grow a finished invocation.
pub fn Fn(Parameters: &Value) {
	let Some(Session) = Parameters.get(1) else {
		return;
	};

	let SessionKey = match Session {
		Value::Number(Number) => Number.to_string(),

		Value::String(Text) => Text.clone(),

		_ => return,
	};

	let Handle = Parameters.get(0).and_then(Value::as_u64);

	let Data = Parameters.get(2).cloned().unwrap_or(Value::Null);

	if let Ok(mut Invocations) = SearchInvocations().lock() {
		if let Some(Invocation) = Invocations.get_mut(&SessionKey) {
			if Handle.map(|Value_| Value_ == Invocation.Handle).unwrap_or(true)
			{
				Invocation.Batches.push(Data);

				Invocation.LastBatchAt = Hosted::Time::Now_Millis::Fn();
			}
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

use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};

use super::SearchInvocations::Fn as SearchInvocations;
