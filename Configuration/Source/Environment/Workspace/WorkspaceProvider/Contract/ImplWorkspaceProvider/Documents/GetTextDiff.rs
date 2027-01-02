//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Contract::ImplWorkspaceProvider::Documents::GetTextDiff: computes a line-level diff between the documents at `OriginalURI` and `ModifiedURI`

/// Computes a line-level diff between the documents at `OriginalURI` and
/// `ModifiedURI`.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	OriginalURI:Url,

	ModifiedURI:Url,

	Options:Option<
		Common::Workspace::DTO::TextDiff::TextDiffOptions::TextDiffTextDiffOptions,

	>,
) -> Result<
	Common::Workspace::DTO::TextDiff::TextDiffResponse::TextDiffTextDiffResponse,

	Error_Common::ErrorCommon,

>{
	let OriginalText = WorkspaceDocumentText(Environment, &OriginalURI).await?;

	let ModifiedText = WorkspaceDocumentText(Environment, &ModifiedURI).await?;

	let SplitLines = |Text: &str| -> Vec<String> {
		Text.split('\n')
			.map(|Line| Line.trim_end_matches('\r').to_string())
			.collect()
	};

	let IgnoreWhitespace = Options
		.as_ref()
		.and_then(|Each| Each.IgnoreTrimWhitespace)
		.unwrap_or(false);

	let (Changes, MayBeIncomplete) = TextDiffChanges(
		&SplitLines(&OriginalText),
		&SplitLines(&ModifiedText),
		IgnoreWhitespace,
	);

	Ok(Common::Workspace::DTO::TextDiff::TextDiffResponse::TextDiffTextDiffResponse {
		Changes,

		Complete:
			Common::Workspace::DTO::TextDiff::TextDiffComplete::TextDiffTextDiffComplete {
				Identical:OriginalText == ModifiedText,

				MayBeIncomplete,

				Moves:Vec::new(),
			},
	})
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
