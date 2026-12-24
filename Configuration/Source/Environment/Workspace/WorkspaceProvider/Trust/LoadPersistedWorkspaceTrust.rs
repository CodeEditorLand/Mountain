//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Trust::LoadPersistedWorkspaceTrust: leaf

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

use super::WorkspaceTrustStorageKey::Fn as WorkspaceTrustStorageKey;
/// Reads the persisted trust decision for the current workspace, if one was
/// stored. Storage failures are logged and treated as "no decision".
pub(in crate::Environment::Workspace::WorkspaceProvider) async fn Fn(
	Environment:&MountainEnvironment,
) -> Option<bool> {
	let Key = WorkspaceTrustStorageKey(Environment)?;

	match Environment.GetStorageValue(true, &Key).await {
		Ok(Some(Value::Bool(Trusted))) => Some(Trusted),

		Ok(_) => None,

		Err(Error) => {
			dev_log!(
				"workspaces",
				"warn: [WorkspaceProvider] Failed to read persisted trust \
				 for '{}': {}",
				Key,
				Error
			);

			None
		},
	}
}
