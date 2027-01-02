//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Registration::ProviderRegistration: looks up a canonical-URI or edit-session-identity provider registration for `Scheme`, returning the provider handle and owning sidecar

/// Looks up a canonical-URI or edit-session-identity provider registration for
/// `Scheme`, returning the provider handle and owning sidecar.
pub(crate) fn Fn(
	Registry:&crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::CoreRegistryRowType,

	Scheme: &str,
) -> Option<(u32, String)> {
	let Entry = Registry.Get(Scheme)?;

	let SideCar = Entry
		.get("sidecar")
		.and_then(Value::as_str)
		.filter(|Text| !Text.is_empty())
		.unwrap_or(crate::Relay::Target::Const)
		.to_string();

	Some((
		Entry.get("handle").and_then(Value::as_u64).unwrap_or(0) as u32,
		SideCar,
	))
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
