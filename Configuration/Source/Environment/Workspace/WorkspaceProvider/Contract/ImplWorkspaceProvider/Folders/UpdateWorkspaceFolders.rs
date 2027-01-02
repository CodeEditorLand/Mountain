//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Contract::ImplWorkspaceProvider::Folders::UpdateWorkspaceFolders: replaces the `[Start, Start + DeleteCount)` folder range with `Added` and notifies the workspace delta

/// Replaces the `[Start, Start + DeleteCount)` folder range with `Added`
/// and notifies the workspace delta.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	Start: u32,

	DeleteCount: u32,

	Added: Vec<Value>,
) -> Result<bool, Error_Common::ErrorCommon> {
	let mut Folders =
		(&Environment.ApplicationState.Workspace).GetWorkSpaceFolders();

	let StartIndex = (Start as usize).min(Folders.len());

	let EndIndex =
		StartIndex.saturating_add(DeleteCount as usize).min(Folders.len());

	let mut ParsedAdded: Vec<WorkSpaceFolderStateDTO> = Vec::new();

	for Entry in &Added {
		let URIValue =
			Entry.get("uri").cloned().unwrap_or_else(|| Entry.clone());

		let URIString = match &URIValue {
			Value::String(Text) => Text.clone(),

			Value::Object(Object) => {
				Object
					.get("value")
					.or_else(|| Object.get("external"))
					.or_else(|| Object.get("path"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string()
			},

			_ => String::new(),
		};

		if URIString.is_empty() {
			continue;
		}

		let Ok(URI) = Url::parse(&URIString) else {
			continue;
		};

		let Name = Entry
			.get("name")
			.and_then(Value::as_str)
			.map(str::to_string)
			.unwrap_or_else(|| {
				URI.path()
					.trim_end_matches('/')
					.rsplit('/')
					.next()
					.unwrap_or("")
					.to_string()
			});

		if let Ok(Folder) = WorkSpaceFolderStateDTO::New(URI, Name, 0) {
			ParsedAdded.push(Folder);
		}
	}

	let Changed = DeleteCount > 0 || !ParsedAdded.is_empty();

	let AddedURIs: Vec<Url> =
		ParsedAdded.iter().map(|Folder| Folder.URI.clone()).collect();

	Folders.splice(StartIndex..EndIndex, ParsedAdded);

	for (Index, Folder) in Folders.iter_mut().enumerate() {
		Folder.Index = Index;
	}

	if Changed {
		#[cfg(not(feature = "ReactorWorkspaceState"))]
		crate::ApplicationState::State::WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndNotify::Fn(
			&Environment.ApplicationState,

			Folders,
		);

		#[cfg(feature = "ReactorWorkspaceState")]
		crate::ApplicationState::State::WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndNotify::Fn(
			&Environment.ApplicationState,

			Folders,
		)
		.await;
	}

	for FolderURI in &AddedURIs {
		Environment.AnnounceWorkspaceFolderIdentity(FolderURI).await;
	}

	Ok(Changed)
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
