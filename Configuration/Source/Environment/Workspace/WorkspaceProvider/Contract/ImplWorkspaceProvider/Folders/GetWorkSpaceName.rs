//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Contract::ImplWorkspaceProvider::Folders::GetWorkSpaceName: gets the name of the current workspace

/// Gets the name of the current workspace.
///
/// # Errors
///
/// Currently never returns `Err`.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,
) -> Result<Option<String>, Error_Common::ErrorCommon> {
	// Prefer the `.code-workspace` file stem (for example `smoketest` for
	// `smoketest.code-workspace`), matching VS Code's workspace label and
	// the title the workbench derives from the configuration path.
	if let Some(ConfigurationPath) =
		Environment.ApplicationState.Workspace.GetConfigurationPath()
	{
		if let Some(Stem) =
			ConfigurationPath.file_stem().and_then(|Stem| Stem.to_str())
		{
			if !Stem.is_empty() {
				return Ok(Some(Stem.to_string()));
			}
		}
	}

	// Single-folder mode: the first folder's display name.
	let Folders = Environment.ApplicationState.Workspace.GetWorkSpaceFolders();

	if let Some(First) = Folders.first() {
		let Name = First.GetDisplayName();

		if !Name.is_empty() {
			return Ok(Some(Name));
		}
	}

	Ok(None)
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
