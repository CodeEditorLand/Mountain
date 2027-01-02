//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Trust::WorkspaceTrustBridgeDecision: decides whether the renderer's trust list trusts the current workspace

/// Decides whether the renderer's trust list trusts the current workspace.
/// The list is the stock `IWorkspaceTrustInfo` `uriTrustInfo` array; the
/// workspace is trusted when every workspace URI (`WorkspaceTrustWorkspaceUris`
/// - folders plus the saved workspace configuration file) has a matching
/// `trusted: true` entry whose URI equals or is a parent of it (the renderer's
/// `isEqualOrParent` rule), with a path-segment boundary so `/work/a` does not
/// match `/work/ab`.
///
/// Returns `None` when no workspace URI is registered, so an empty workspace
/// never overrides the provider's own default.
pub(crate) fn Fn(
	Environment: &MountainEnvironment,

	Text: &str,
) -> Option<bool> {
	let Uris = WorkspaceTrustWorkspaceUris(Environment);

	if Uris.is_empty() {
		return None;
	}

	let Info = match serde_json::from_str::<Value>(Text) {
		Ok(Value) => Value,

		Err(_) => return None,
	};

	let Entries = Info.get("uriTrustInfo").and_then(Value::as_array);

	for Target in &Uris {
		let Target = Target.trim_end_matches('/').to_ascii_lowercase();

		let mut Trusted = false;

		if let Some(Entries) = Entries {
			for Entry in Entries {
				if Entry.get("trusted").and_then(Value::as_bool) != Some(true) {
					continue;
				}

				let Some(URI) = WorkspaceTrustEntryUri(Entry) else {
					continue;
				};

				let Candidate = URI.trim_end_matches('/').to_ascii_lowercase();

				if Candidate.is_empty() {
					continue;
				}

				let Matches = Target == Candidate
					|| (Target.starts_with(Candidate.as_str())
						&& Target[Candidate.len()..].starts_with('/'));

				if Matches {
					Trusted = true;

					break;
				}
			}
		}

		if !Trusted {
			return Some(false);
		}
	}

	Some(true)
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

use super::ReadWorkspaceTrustBridge::Fn as ReadWorkspaceTrustBridge;

use super::WorkspaceTrustEntryUri::Fn as WorkspaceTrustEntryUri;

use super::WorkspaceTrustWorkspaceUris::Fn as WorkspaceTrustWorkspaceUris;
