//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Trust::WorkspaceTrustBridgeState: the trust value the stock renderer reported when Mountain last merged or published the bridge, keyed by workspace identifier

/// The trust value the stock renderer reported when Mountain last merged or
/// published the bridge, keyed by workspace identifier. One value per open
/// workspace lets `PersistWorkspaceTrust` forward a provider-initiated
/// decision to the renderer only when it differs from what the renderer
/// already holds, and lets a renderer write that only repeats the last synced
/// value skip the provider round trip.
static Const: OnceLock<Mutex<Option<(String, bool)>>> = OnceLock::new();

/// The bridge state slot, initialized on first use.
pub(crate) fn Fn() -> &'static Mutex<Option<(String, bool)>> {
	Const.get_or_init(|| Mutex::new(None))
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
