//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Trust::NotifyWorkspaceTrustTransition: the extension-host notifications for a trust transition from `WasTrusted` to `Trusted`

/// The extension-host notifications for a trust transition from `WasTrusted` to
/// `Trusted`: `$onDidGrantWorkspaceTrust` only when trust is granted
/// (false -> true) and `$onDidChangeWorkspaceTrustedFolders` on every change.
/// Empty when the value did not change. The caller sends each row to its
/// sidecar.
pub(crate) fn Fn(
	WasTrusted: bool,

	Trusted: bool,
) -> Vec<(String, serde_json::Value)> {
	let mut Rows: Vec<(String, serde_json::Value)> = Vec::new();

	if Trusted == WasTrusted {
		return Rows;
	}

	if Trusted {
		Rows.push((
			"$onDidGrantWorkspaceTrust".to_string(),
			serde_json::json!({}),
		));
	}

	Rows.push((
		"$onDidChangeWorkspaceTrustedFolders".to_string(),
		serde_json::json!({ "trusted": Trusted }),
	));

	Rows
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
