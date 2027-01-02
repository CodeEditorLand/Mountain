//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Trust::PublishWorkspaceTrustBridge: writes provider-initiated trust to the stock renderer's `content.trust.model.key` list so the workbench reads it back on hydrate

/// Writes provider-initiated trust to the stock renderer's
/// `content.trust.model.key` list so the workbench reads it back on hydrate.
/// A `true` decision adds one `trusted: true` entry for every workspace URI
/// (`WorkspaceTrustWorkspaceUris`: folders and the saved workspace
/// configuration file), replacing stale entries with the same URI; a `false`
/// decision removes them. Every other entry in the list is preserved.
/// `UpdateStorageValue` emits `sky://storage/changed` for the key itself, so
/// the renderer's `storage.onDidChangeStorage` listener receives the merged
/// list without a second emit here. A missing workspace or a storage failure
/// is logged and never fails the caller.
pub(crate) async fn Fn(Environment: &MountainEnvironment, Trusted: bool) {
	let Uris = WorkspaceTrustWorkspaceUris(Environment);

	if Uris.is_empty() {
		return;
	}

	let Targets: Vec<String> = Uris
		.iter()
		.map(|URI| URI.trim_end_matches('/').to_ascii_lowercase())
		.collect();

	let mut Info = match Environment
		.GetStorageValue(true, WorkspaceTrustMementoKey)
		.await
	{
		Ok(Some(Value::String(Text))) => {
			serde_json::from_str::<Value>(&Text).unwrap_or_else(|_| json!({}))
		},

		Ok(Some(Value)) if Value.is_object() => Value,

		_ => json!({}),
	};

	if !Info.is_object() {
		Info = json!({});
	}

	let Before: Vec<Value> = Info
		.get("uriTrustInfo")
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

	let mut Entries: Vec<Value> = Before
		.iter()
		.filter(|Entry| {
			WorkspaceTrustEntryUri(Entry).map_or(true, |Existing| {
				let Known = Existing.trim_end_matches('/').to_ascii_lowercase();

				!Targets.iter().any(|Target| *Target == Known)
			})
		})
		.cloned()
		.collect();

	if Trusted {
		for URI in &Uris {
			if let Some(Components) = WorkspaceTrustUriComponents(URI) {
				let mut Entry = serde_json::Map::new();

				Entry.insert("uri".to_string(), Components);

				Entry.insert("trusted".to_string(), Value::Bool(true));

				Entries.push(Value::Object(Entry));
			}
		}
	}

	if Before.len() == Entries.len() {
		return;
	}

	if let Value::Object(Root) = &mut Info {
		Root.insert("uriTrustInfo".to_string(), Value::Array(Entries));
	}

	let Text = Info.to_string();

	if let Err(Error) = Environment
		.UpdateStorageValue(
			true,
			WorkspaceTrustMementoKey.to_string(),
			Some(Value::String(Text)),
		)
		.await
	{
		dev_log!(
			"workspaces",
			"warn: [WorkspaceProvider] Failed to publish bridge trust for '{}': {}",
			WorkspaceTrustMementoKey,
			Error
		);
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

use super::WorkspaceTrustMementoKey::Const as WorkspaceTrustMementoKey;

use super::WorkspaceTrustUriComponents::Fn as WorkspaceTrustUriComponents;

use super::WorkspaceTrustWorkspaceUris::Fn as WorkspaceTrustWorkspaceUris;
