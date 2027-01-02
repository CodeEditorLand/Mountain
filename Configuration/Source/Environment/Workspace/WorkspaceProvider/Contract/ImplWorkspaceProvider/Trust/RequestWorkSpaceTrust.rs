//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Contract::ImplWorkspaceProvider::Trust::RequestWorkSpaceTrust: prompts the user to trust the current workspace

/// Prompts the user to trust the current workspace.
///
/// Returns `Ok(true)` without prompting when the workspace is already
/// trusted. Otherwise shows a message with the caller's `message` and
/// `buttons` (VS Code `WorkspaceTrustRequestOptions` shape; each button
/// keeps its `label` and optional `type`), stores the answer in
/// `WorkspaceState`, persists it to global storage and mirrors it into the
/// renderer's trust list (`PersistWorkspaceTrust`), emits
/// `sky://workspace/trustChanged` and returns it. An explicit persisted
/// decision is hydrated before the already-trusted check through
/// `Trust::ApplyWorkspaceTrustBridge`.
///
/// # Errors
///
/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the prompt
/// cannot be shown or times out.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	Options: Option<Value>,
) -> Result<bool, Error_Common::ErrorCommon> {
	// An explicit persisted decision (the stock renderer's
	// `content.trust.model.key` list first, then Mountain's
	// `workspace.trust.<workspaceIdentifier>`) overrides the default trust
	// flag. Without one, keep the in-memory value.
	if let Some(Persisted) = ApplyWorkspaceTrustBridge(Environment).await {
		if Persisted {
			return Ok(true);
		}
	}

	// Remember the decision before prompting so the extension-host trust
	// notifications fire only on an actual transition.
	let WasTrusted = Environment.ApplicationState.Workspace.GetTrustStatus();

	if Environment.ApplicationState.Workspace.GetTrustStatus() {
		dev_log!(
			"workspaces",
			"[WorkspaceProvider] RequestWorkSpaceTrust: workspace already \
			 trusted"
		);

		return Ok(true);
	}

	let Message = Options
		.as_ref()
		.and_then(|Each| Each.get("message"))
		.and_then(Value::as_str)
		.filter(|Text| !Text.is_empty())
		.unwrap_or("Do you trust the authors of the files in this workspace?")
		.to_string();

	// VS Code `WorkspaceTrustRequestOptions.buttons`: `[{label, type}]`
	// where `type` is `Continue` (grant trust) or `Cancel`. Keep the
	// label as the action title (Sky resolves the clicked title) and the
	// type so the answer maps back to a boolean.
	let mut Actions: Vec<Value> = Vec::new();

	if let Some(Buttons) = Options
		.as_ref()
		.and_then(|Each| Each.get("buttons"))
		.and_then(Value::as_array)
	{
		for Button in Buttons {
			let Some(Label) = Button
				.get("label")
				.and_then(Value::as_str)
				.or_else(|| Button.as_str())
			else {
				continue;
			};

			let mut Action = serde_json::Map::new();

			Action
				.insert("title".to_string(), Value::String(Label.to_string()));

			if let Some(Kind) = Button.get("type") {
				Action.insert("type".to_string(), Kind.clone());
			}

			Actions.push(Value::Object(Action));
		}
	}

	if Actions.is_empty() {
		Actions = vec![
			serde_json::json!({ "title": "Trust Workspace", "type": "Continue" }),
			serde_json::json!({ "title": "Don't Trust", "type": "Cancel" }),
		];
	}

	// The first button (or a `Continue`-typed button) grants trust; a
	// dismissed prompt or a `Cancel` button denies it.
	let Trusted = match Environment
		.ShowMessage(
			Severity::DTOSeverityEnum::Info,
			Message,
			Some(serde_json::json!({
				"actions": Actions.clone(),
				"modal": true,
			})),
		)
		.await?
	{
		Some(Title) => {
			match Actions.iter().find(|Action| {
				Action.get("title").and_then(Value::as_str)
					== Some(Title.as_str())
			}) {
				Some(Action) => {
					Action
						.get("type")
						.and_then(Value::as_str)
						.map(|Kind| !Kind.eq_ignore_ascii_case("Cancel"))
						.unwrap_or(true)
				},

				None => false,
			}
		},

		None => false,
	};

	#[cfg(not(feature = "ReactorWorkspaceState"))]
	Environment.ApplicationState.Workspace.SetTrustStatus(Trusted);

	#[cfg(feature = "ReactorWorkspaceState")]
	Environment.ApplicationState.Workspace.SetTrustStatus(Trusted).await;

	PersistWorkspaceTrust(Environment, Trusted).await;

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Environment.ApplicationHandle,
		"sky://workspace/trustChanged",
		serde_json::json!({ "trusted": Trusted }),
	);

	// Mirror the transition to the extension host through the shared trust
	// notification owner: `$onDidGrantWorkspaceTrust` fires only when trust
	// is granted (false -> true); `$onDidChangeWorkspaceTrustedFolders`
	// fires on every trust change.
	for (Method, Payload) in NotifyWorkspaceTrustTransition(WasTrusted, Trusted)
	{
		match Vine::Client::Dispatch::SendNotification::Fn(
			"cocoon-main".to_string(),
			Method,
			Payload,
		)
		.await
		{
			Ok(()) => {},

			Err(Error) => {
				crate::dev_log!(
					"ipc",
					"warn: [SkyEmit] Cocoon notification failed: {:?}",
					Error
				);
			},
		}
	}

	dev_log!(
		"workspaces",
		"[WorkspaceProvider] RequestWorkSpaceTrust: user answered \
		 trusted={}",
		Trusted
	);

	use Common::UserInterface::{
		DTO::Severity,
		Provider::UserInterfaceProviderTrait as _,
	};
	use tauri::Emitter;

	Ok(Trusted)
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

use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};

use crate::Environment::Workspace::WorkspaceProvider::Cache::FindFilesCacheKey::CacheFindFilesCacheKey as FindFilesCacheKey;

use crate::Environment::Workspace::WorkspaceProvider::Cache::FindFilesCachePut::Fn as FindFilesCachePut;

use crate::Environment::Workspace::WorkspaceProvider::Cache::FindFilesCacheGet::Fn as FindFilesCacheGet;

use crate::Environment::Workspace::WorkspaceProvider::Search::Session::SearchInvocationTimeoutMilliseconds::Const as SearchInvocationTimeoutMilliseconds;

use crate::Environment::Workspace::WorkspaceProvider::Search::Session::OpenSearchInvocation::Fn as OpenSearchInvocation;

use crate::Environment::Workspace::WorkspaceProvider::Search::Session::SearchSessionGuard::SessionSearchSessionGuard as SearchSessionGuard;

use crate::Environment::Workspace::WorkspaceProvider::Search::Session::SettleSearchInvocation::Fn as SettleSearchInvocation;

use crate::Environment::Workspace::WorkspaceProvider::Search::Queries::SearchGlobMap::Fn as SearchGlobMap;

use crate::Environment::Workspace::WorkspaceProvider::Search::Queries::SearchFolderQueries::Fn as SearchFolderQueries;

use crate::Environment::Workspace::WorkspaceProvider::Search::Queries::SearchCacheKey::Fn as SearchCacheKey;

use crate::Environment::Workspace::WorkspaceProvider::Search::Queries::FileSearchURLs::Fn as FileSearchURLs;

use crate::Environment::Workspace::WorkspaceProvider::Search::Queries::TextSearchMatches::Fn as TextSearchMatches;

use crate::Environment::Workspace::WorkspaceProvider::Registration::SearchRegistration::Fn as SearchRegistration;

use crate::Environment::Workspace::WorkspaceProvider::Registration::URIStartsWithFolder::Fn as URIStartsWithFolder;

use crate::Environment::Workspace::WorkspaceProvider::Cache::FindFilesInFlight::Fn as FindFilesInFlight;

use crate::Environment::Workspace::WorkspaceProvider::Trust::PersistWorkspaceTrust::Fn as PersistWorkspaceTrust;

use crate::Environment::Workspace::WorkspaceProvider::Trust::ApplyWorkspaceTrustBridge::Fn as ApplyWorkspaceTrustBridge;

use crate::Environment::Workspace::WorkspaceProvider::Trust::NotifyWorkspaceTrustTransition::Fn as NotifyWorkspaceTrustTransition;

use crate::Environment::Workspace::WorkspaceProvider::Documents::WorkspaceDocumentText::Fn as WorkspaceDocumentText;

use crate::Environment::Workspace::WorkspaceProvider::Documents::TextDiffChanges::Fn as TextDiffChanges;

use crate::Environment::Workspace::WorkspaceProvider::Documents::DecodeContentBytes::Fn as DecodeContentBytes;

use crate::Environment::Workspace::WorkspaceProvider::Documents::DecodeWithEncoding::Fn as DecodeWithEncoding;

use bbtree::unsync::BBTreeSet;
