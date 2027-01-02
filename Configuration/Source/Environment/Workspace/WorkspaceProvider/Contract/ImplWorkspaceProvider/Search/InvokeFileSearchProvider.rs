//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Contract::ImplWorkspaceProvider::Search::InvokeFileSearchProvider: invokes the file-search provider registered for `Scheme`; `file` runs the local workspace walk

/// Invokes the file-search provider registered for `Scheme`; `file` runs
/// the local workspace walk, a non-`file` scheme forwards to the owning
/// extension host and collects its streamed file matches.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	Scheme: String,

	Query:Common::Workspace::DTO::Search::FileSearchQuery::SearchFileSearchQuery,

	Options:Common::Workspace::DTO::Search::FileSearchOptions::SearchFileSearchOptions,
) -> Result<Vec<Url>, Error_Common::ErrorCommon> {
	if Scheme == "file" || Scheme.is_empty() {
		let Pattern = if !Query.Pattern.is_empty() {
			Query.Pattern
		} else {
			Options.Search.Includes.first().cloned().unwrap_or_default()
		};

		let Exclude =
			Options.Search.Excludes.first().map(|Pattern| json!(Pattern));

		return Environment
			.FindFilesInWorkSpace(
				json!(Pattern),
				Exclude,
				Options.MaxResults.map(|Max| Max as usize),
				Options.Search.UseIgnoreFiles,
				Options.Search.FollowSymlinks,
			)
			.await;
	}

	let (Handle, SideCar) = SearchRegistration(
		&Environment
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.FileSearchProviders,
		&Scheme,
	)
	.ok_or_else(|| {
		Error_Common::ErrorCommon::FeatureNotAvailable {
			FeatureName: format!(
				"Workspace::InvokeFileSearchProvider('{}')",
				Scheme
			),
		}
	})?;

	let FolderQueries = SearchFolderQueries(Environment, &Options.Search, None);

	if FolderQueries.is_empty() {
		return Ok(Vec::new());
	}

	let IncludeMap = SearchGlobMap(&Options.Search.Includes);

	let ExcludeMap = SearchGlobMap(&Options.Search.Excludes);

	let mut RawQuery = json!({
		"filePattern": Query.Pattern,
		"folderQueries": FolderQueries,
		"type": 1,
	});

	if let Some(Object) = RawQuery.as_object_mut() {
		if let Some(MaxResults) = Options.MaxResults {
			Object.insert("maxResults".to_string(), json!(MaxResults));
		}

		if let Some(CacheKey) = SearchCacheKey(&Options.Session) {
			Object.insert("cacheKey".to_string(), json!(CacheKey));
		}

		if !IncludeMap.as_object().map(|Map| Map.is_empty()).unwrap_or(true) {
			Object.insert("includePattern".to_string(), IncludeMap);
		}

		if !ExcludeMap.as_object().map(|Map| Map.is_empty()).unwrap_or(true) {
			Object.insert("excludePattern".to_string(), ExcludeMap);
		}
	}

	let Session = OpenSearchInvocation(Handle);

	let _SessionGuard = SearchSessionGuard(Session);

	let Outcome = Vine::Client::Dispatch::SendRequest::Fn(
		&SideCar,
		"search.provideFileSearchResults".to_string(),
		json!({
			"handle": Handle,
			"query": RawQuery,
			"scheme": Scheme.clone(),
			"session": Session,
		}),
		SearchInvocationTimeoutMilliseconds,
	)
	.await;

	let Batches = SettleSearchInvocation(Session).await;

	match Outcome {
		Ok(_) => Ok(FileSearchURLs(&Batches)),

		Err(Error) => {
			Err(Error_Common::ErrorCommon::IPCError {
				Description: format!(
					"Workspace::InvokeFileSearchProvider('{}'): {}",
					Scheme, Error
				),
			})
		},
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
