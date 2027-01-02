//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Registration::SetProviderState: records one provider state transition on the entry keyed by `Scheme`

/// Records one provider state transition on the entry keyed by `Scheme`.
pub(crate) fn Fn(
	Registry:&crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::CoreRegistryRowType,

	Scheme: &str,

	State: &str,

	Field: &str,

	Value: Value,
) {
	// The detached reactor command closure must own its captures, so the
	// borrowed `State`/`Field` labels become owned strings first.
	let State = State.to_string();

	let Field = Field.to_string();

	let _ = crate::MainThreadWriteSync!(
		Registry,
		UpdateEntry(Scheme, move |Entry| {
			Entry.insert("state".to_string(), json!(State));

			Entry.insert(Field, Value);
		})
	);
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
