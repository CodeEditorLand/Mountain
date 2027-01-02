//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Contract::ImplWorkspaceProvider::WorkspaceProviderTrait: leaf

#[async_trait]
impl Workspace::Provider::WorkspaceProviderTrait for MountainEnvironment {
	/// Retrieves information about all currently open workspace folders.
	async fn GetWorkSpaceFoldersInfo(
		&self,
	) -> Result<Vec<(Url, String, usize)>, Error_Common::ErrorCommon> {
		super::Folders::GetWorkSpaceFoldersInfo::Fn(self).await
	}

	/// Retrieves information for the specific workspace folder that contains a
	/// given URI.
	async fn GetWorkSpaceFolderInfo(
		&self,

		URIToMatch: Url,
	) -> Result<Option<(Url, String, usize)>, Error_Common::ErrorCommon> {
		super::Folders::GetWorkSpaceFolderInfo::Fn(self, URIToMatch).await
	}

	/// Gets the name of the current workspace.
	async fn GetWorkSpaceName(
		&self,
	) -> Result<Option<String>, Error_Common::ErrorCommon> {
		super::Folders::GetWorkSpaceName::Fn(self).await
	}

	/// Gets the path to the workspace configuration file (`.code-workspace`).
	async fn GetWorkSpaceConfigurationPath(
		&self,
	) -> Result<Option<PathBuf>, Error_Common::ErrorCommon> {
		super::Folders::GetWorkSpaceConfigurationPath::Fn(self).await
	}

	/// Checks if the current workspace is trusted.
	async fn IsWorkSpaceTrusted(
		&self,
	) -> Result<bool, Error_Common::ErrorCommon> {
		super::Trust::IsWorkSpaceTrusted::Fn(self).await
	}

	/// Prompts the user to trust the current workspace.
	async fn RequestWorkSpaceTrust(
		&self,

		Options: Option<Value>,
	) -> Result<bool, Error_Common::ErrorCommon> {
		super::Trust::RequestWorkSpaceTrust::Fn(self, Options).await
	}

	/// Finds files in the workspace matching the specified query.
	async fn FindFilesInWorkSpace(
		&self,

		IncludePatternDTO: Value,

		ExcludePatternDTO: Option<Value>,

		MaxResults: Option<usize>,

		UseIgnoreFiles: bool,

		FollowSymlinks: bool,
	) -> Result<Vec<Url>, Error_Common::ErrorCommon> {
		super::Search::FindFilesInWorkSpace::Fn(
			self,
			IncludePatternDTO,
			ExcludePatternDTO,
			MaxResults,
			UseIgnoreFiles,
			FollowSymlinks,
		)
		.await
	}

	/// Opens a file in the editor by emitting the same
	/// `sky://editor/openDocument` event the workbench's
	/// `IEditorService.openEditor(uri)` path produces. Sky's bridge
	/// listens on this event and forwards through to the live
	/// `__CEL_SERVICES__.Commands.executeCommand("vscode.open", ...)`
	/// inside the Output workbench bundle, which is what actually
	/// surfaces the file in the editor area.
	async fn OpenFile(
		&self,

		path: PathBuf,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Documents::OpenFile::Fn(self, path).await
	}

	/// Returns the workspace configuration file as a `file://` URL, if any.
	async fn GetWorkSpaceFile(
		&self,
	) -> Result<Option<Url>, Error_Common::ErrorCommon> {
		super::Folders::GetWorkSpaceFile::Fn(self).await
	}

	/// Returns the single workspace folder's native path, if there is exactly
	/// one folder. The folder is selected through `GetWorkspaceScope` with no
	/// configuration, so the single-folder scope rule lives in one place.
	async fn GetRootPath(
		&self,
	) -> Result<Option<String>, Error_Common::ErrorCommon> {
		super::Folders::GetRootPath::Fn(self).await
	}

	/// Returns the open documents from the document mirror as JSON values.
	async fn GetTextDocuments(
		&self,
	) -> Result<Vec<Value>, Error_Common::ErrorCommon> {
		super::Documents::GetTextDocuments::Fn(self).await
	}

	/// Returns the workspace folder containing `URI` as `{ uri, name, index }`.
	async fn GetWorkSpaceFolder(
		&self,

		URI: Url,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		super::Folders::GetWorkSpaceFolder::Fn(self, URI).await
	}

	/// Returns `URI` relative to its workspace folder, optionally prefixed
	/// with the folder name.
	async fn AsRelativePath(
		&self,

		URI: Url,

		IncludeWorkspaceFolder: bool,
	) -> Result<String, Error_Common::ErrorCommon> {
		super::Folders::AsRelativePath::Fn(
			self,
			URI,
			IncludeWorkspaceFolder,
		)
		.await
	}

	/// Reports whether `URI` is trusted. Trust is workspace-level, so this
	/// answers from the workspace trust state. For a non-`file` URI whose
	/// scheme has a registered canonical-URI provider, the canonical URI is
	/// requested through the provider first (workspace-trust canonicalization);
	/// the answer itself remains the workspace-level trust flag.
	async fn IsResourceTrusted(
		&self,

		URI: Url,
	) -> Result<bool, Error_Common::ErrorCommon> {
		super::Trust::IsResourceTrusted::Fn(self, URI).await
	}

	/// Searches file contents across the workspace by delegating to
	/// `Search::WorkbenchSearch::TextSearch`.
	async fn FindTextInFiles(
		&self,

		Query: Value,

		Options: Value,
	) -> Result<Value, Error_Common::ErrorCommon> {
		super::Search::FindTextInFiles::Fn(self, Query, Options).await
	}

	/// Registers a recursive file-system watcher for the glob's base (or the
	/// first workspace folder) and returns its numeric handle.
	async fn CreateFileSystemWatcher(
		&self,

		GlobPattern: Value,

		IgnoreCreate: bool,

		IgnoreChange: bool,

		IgnoreDelete: bool,
	) -> Result<u32, Error_Common::ErrorCommon> {
		super::Registration::CreateFileSystemWatcher::Fn(
			self,
			GlobPattern,
			IgnoreCreate,
			IgnoreChange,
			IgnoreDelete,
		)
		.await
	}

	/// Registers a file-system provider for `Scheme` by delegating to the
	/// `FileSystem::Provider::Trait` implementation, which records the
	/// scheme → handle/capabilities entry in
	/// `Environment::FileSystemProvider::Registry`.
	async fn RegisterFileSystemProvider(
		&self,

		Scheme: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,

		Options: Option<Value>,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Registration::Providers::RegisterFileSystemProvider::Fn(
			self,
			Scheme,
			ProviderHandle,
			SideCarIdentifier,
			Options,
		)
		.await
	}

	/// Replaces the `[Start, Start + DeleteCount)` folder range with `Added`
	/// and notifies the workspace delta.
	async fn UpdateWorkspaceFolders(
		&self,

		Start: u32,

		DeleteCount: u32,

		Added: Vec<Value>,
	) -> Result<bool, Error_Common::ErrorCommon> {
		super::Folders::UpdateWorkspaceFolders::Fn(
			self,
			Start,
			DeleteCount,
			Added,
		)
		.await
	}

	/// Opens a tunnel and records its descriptor in the service registry.
	async fn OpenTunnel(
		&self,

		Options: Value,
	) -> Result<Value, Error_Common::ErrorCommon> {
		super::Tunnels::OpenTunnel::Fn(self, Options).await
	}

	/// Returns every open tunnel descriptor.
	async fn GetTunnels(
		&self,
	) -> Result<Vec<Value>, Error_Common::ErrorCommon> {
		super::Tunnels::GetTunnels::Fn(self).await
	}

	/// Registers a text-document content provider for `Scheme` in the
	/// language-feature provider registry.
	async fn RegisterTextDocumentContentProvider(
		&self,

		Scheme: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Registration::Providers::RegisterTextDocumentContentProvider::Fn(
			self,
			Scheme,
			ProviderHandle,
			SideCarIdentifier,
		)
		.await
	}

	/// Registers a task provider for `TaskType` in the task execution state.
	async fn RegisterTaskProvider(
		&self,

		TaskType: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Registration::Providers::RegisterTaskProvider::Fn(
			self,
			TaskType,
			ProviderHandle,
			SideCarIdentifier,
		)
		.await
	}

	/// Registers a notebook serializer in the notebook feature state.
	async fn RegisterNotebookSerializer(
		&self,

		NotebookType: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,

		Options: Option<Value>,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Registration::Providers::RegisterNotebookSerializer::Fn(
			self,
			NotebookType,
			ProviderHandle,
			SideCarIdentifier,
			Options,
		)
		.await
	}

	/// Registers a remote-authority resolver in the language-feature provider
	/// registry (authority prefix + handle record). Authority resolution itself
	/// stays with the stock workbench `$resolveAuthority` flow and the
	/// installed resolver extension, which the stock ext host answers over the
	/// native extension-host RPC; this record is the Mountain-side registration
	/// mirror.
	async fn RegisterRemoteAuthorityResolver(
		&self,

		AuthorityPrefix: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Registration::Providers::RegisterRemoteAuthorityResolver::Fn(
			self,
			AuthorityPrefix,
			ProviderHandle,
			SideCarIdentifier,
		)
		.await
	}

	/// Registers a resource-label formatter.
	async fn RegisterResourceLabelFormatter(
		&self,

		FormatterID: String,

		Options: Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Registration::Providers::RegisterResourceLabelFormatter::Fn(
			self,
			FormatterID,
			Options,
		)
		.await
	}

	/// Registers a file-search provider for `Scheme`.
	async fn RegisterFileSearchProvider(
		&self,

		Scheme: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Registration::SearchProviders::RegisterFileSearchProvider::Fn(
			self,
			Scheme,
			ProviderHandle,
			SideCarIdentifier,
		)
		.await
	}

	/// Registers a text-search provider for `Scheme`.
	async fn RegisterTextSearchProvider(
		&self,

		Scheme: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Registration::SearchProviders::RegisterTextSearchProvider::Fn(
			self,
			Scheme,
			ProviderHandle,
			SideCarIdentifier,
		)
		.await
	}

	/// Registers the tunnel provider: the `TunnelProvider` `provider` entry
	/// holds the provider handle and owning sidecar. Its presence is the one
	/// tunnel-provider activity fact (read by
	/// `AsExternalURI::Tunnel::TunnelProviderActive`
	/// and `TunnelProviderSideCar`); no separate `active` flag is written.
	async fn RegisterTunnelProvider(
		&self,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Registration::ServiceProviders::RegisterTunnelProvider::Fn(
			self,
			ProviderHandle,
			SideCarIdentifier,
		)
		.await
	}

	/// Registers a canonical-URI provider for `Scheme`.
	async fn RegisterCanonicalURIProvider(
		&self,

		Scheme: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Registration::ServiceProviders::RegisterCanonicalURIProvider::Fn(
			self,
			Scheme,
			ProviderHandle,
			SideCarIdentifier,
		)
		.await
	}

	/// Registers an edit-session identity provider for `Scheme`.
	async fn RegisterEditSessionIdentityProvider(
		&self,

		Scheme: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Registration::ServiceProviders::RegisterEditSessionIdentityProvider::Fn(
			self,
			Scheme,
			ProviderHandle,
			SideCarIdentifier,
		)
		.await
	}

	/// Registers a port-attributes provider.
	async fn RegisterPortAttributesProvider(
		&self,

		PortSelector: Value,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Registration::ServiceProviders::RegisterPortAttributesProvider::Fn(
			self,
			PortSelector,
			ProviderHandle,
			SideCarIdentifier,
		)
		.await
	}

	/// Registers a timeline provider for `Scheme`.
	async fn RegisterTimelineProvider(
		&self,

		Scheme: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Registration::ServiceProviders::RegisterTimelineProvider::Fn(
			self,
			Scheme,
			ProviderHandle,
			SideCarIdentifier,
		)
		.await
	}

	/// Registers a workspace timeline provider.
	async fn RegisterWorkspaceTimelineProvider(
		&self,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Registration::ServiceProviders::RegisterWorkspaceTimelineProvider::Fn(
			self,
			ProviderHandle,
			SideCarIdentifier,
		)
		.await
	}

	/// Registers an AI text-search provider.
	async fn RegisterAITextSearchProvider(
		&self,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Registration::SearchProviders::RegisterAITextSearchProvider::Fn(
			self,
			ProviderHandle,
			SideCarIdentifier,
		)
		.await
	}

	/// Returns every open workspace folder as a typed
	/// `DTO::WorkspaceFolder`.
	async fn GetWorkSpaceFolders(
		&self,
	) -> Result<
		Vec<Common::Workspace::DTO::Folder::WorkspaceFolder::FolderWorkspaceFolder>,

		Error_Common::ErrorCommon,

	>{
		super::Folders::GetWorkSpaceFolders::Fn(self, Error_Common).await
	}

	/// Resolves the typed workspace folder containing `URI`, or `None`.
	async fn ResolveWorkSpaceFolder(
		&self,

		URI:Url,
	) -> Result<
		Option<Common::Workspace::DTO::Folder::WorkspaceFolder::FolderWorkspaceFolder>,

		Error_Common::ErrorCommon,

	>{
		super::Folders::ResolveWorkSpaceFolder::Fn(
			self,
			URI,
			Error_Common,
		)
		.await
	}

	/// Computes a line-level diff between the documents at `OriginalURI` and
	/// `ModifiedURI`.
	async fn GetTextDiff(
		&self,

		OriginalURI:Url,

		ModifiedURI:Url,

		Options:Option<
			Common::Workspace::DTO::TextDiff::TextDiffOptions::TextDiffTextDiffOptions,

		>,
	) -> Result<
		Common::Workspace::DTO::TextDiff::TextDiffResponse::TextDiffTextDiffResponse,

		Error_Common::ErrorCommon,

	>{
		super::Documents::GetTextDiff::Fn(
			self,
			OriginalURI,
			ModifiedURI,
			Options,
			Common,
			Error_Common,
		)
		.await
	}

	/// Returns the exec-server descriptor for `Authority`.
	async fn GetRemoteExecServer(
		&self,

		Authority:String,
	) -> Result<
		Option<Common::Workspace::DTO::Folder::RemoteExecServer::FolderRemoteExecServer>,

		Error_Common::ErrorCommon,

	>{
		super::Folders::GetRemoteExecServer::Fn(
			self,
			Authority,
			Error_Common,
		)
		.await
	}

	/// Decodes `Content` bytes into text using the requested encoding.
	async fn Decode(
		&self,

		Content: Value,

		Options: Option<Value>,
	) -> Result<String, Error_Common::ErrorCommon> {
		super::Documents::Decode::Fn(self, Content, Options).await
	}

	/// Encodes `Content` into a byte-array JSON value using the requested
	/// encoding.
	async fn Encode(
		&self,

		Content: String,

		Options: Option<Value>,
	) -> Result<Value, Error_Common::ErrorCommon> {
		super::Documents::Encode::Fn(self, Content, Options).await
	}

	/// Finds files matching several glob patterns using `findFiles2` options.
	async fn FindFiles2(
		&self,

		Patterns: Vec<Value>,

		Options:Option<
			Common::Workspace::DTO::Search::FindFiles2Options::SearchFindFiles2Options,

		>,
	) -> Result<Vec<Url>, Error_Common::ErrorCommon> {
		super::Search::FindFiles2::Fn(self, Patterns, Options).await
	}

	/// Atomically applies a sequence of workspace edits, stopping at the first
	/// step that does not fully apply.
	async fn ApplyEditSequence(
		&self,

		Steps:Vec<
			Common::Workspace::DTO::Folder::WorkspaceEditUndoStep::FolderWorkspaceEditUndoStep,

		>,
	) -> Result<bool, Error_Common::ErrorCommon> {
		super::Documents::ApplyEditSequence::Fn(self, Steps).await
	}

	/// Subscribes to `workspace.onWillSaveTextDocument`.
	async fn OnWillSaveTextDocument(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Subscriptions::OnWillSaveTextDocument::Fn(
			self,
			ListenerHandle,
		)
		.await
	}

	/// Subscribes to `workspace.onWillCreateFiles`.
	async fn OnWillCreateFiles(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Subscriptions::OnWillCreateFiles::Fn(self, ListenerHandle).await
	}

	/// Subscribes to `workspace.onDidCreateFiles`.
	async fn OnDidCreateFiles(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Subscriptions::OnDidCreateFiles::Fn(self, ListenerHandle).await
	}

	/// Subscribes to `workspace.onWillDeleteFiles`.
	async fn OnWillDeleteFiles(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Subscriptions::OnWillDeleteFiles::Fn(self, ListenerHandle).await
	}

	/// Subscribes to `workspace.onDidDeleteFiles`.
	async fn OnDidDeleteFiles(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Subscriptions::OnDidDeleteFiles::Fn(self, ListenerHandle).await
	}

	/// Subscribes to `workspace.onWillRenameFiles`.
	async fn OnWillRenameFiles(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Subscriptions::OnWillRenameFiles::Fn(self, ListenerHandle).await
	}

	/// Subscribes to `workspace.onDidRenameFiles`.
	async fn OnDidRenameFiles(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Subscriptions::OnDidRenameFiles::Fn(self, ListenerHandle).await
	}

	/// Subscribes to `workspace.onDidChangeWorkspaceFolders`.
	async fn OnDidChangeWorkspaceFolders(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Subscriptions::OnDidChangeWorkspaceFolders::Fn(
			self,
			ListenerHandle,
		)
		.await
	}

	/// Subscribes to `workspace.onDidGrantWorkspaceTrust`.
	async fn OnDidGrantWorkspaceTrust(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Subscriptions::OnDidGrantWorkspaceTrust::Fn(
			self,
			ListenerHandle,
		)
		.await
	}

	/// Invokes the file-search provider registered for `Scheme`; `file` runs
	/// the local workspace walk, a non-`file` scheme forwards to the owning
	/// extension host and collects its streamed file matches.
	async fn InvokeFileSearchProvider(
		&self,

		Scheme: String,

		Query:Common::Workspace::DTO::Search::FileSearchQuery::SearchFileSearchQuery,

		Options:Common::Workspace::DTO::Search::FileSearchOptions::SearchFileSearchOptions,
	) -> Result<Vec<Url>, Error_Common::ErrorCommon> {
		super::Search::InvokeFileSearchProvider::Fn(
			self,
			Scheme,
			Query,
			Options,
		)
		.await
	}

	/// Invokes the text-search provider registered for `Scheme`; `file` runs
	/// the local text search, a non-`file` scheme forwards to the owning
	/// extension host and collects its streamed text matches.
	async fn InvokeTextSearchProvider(
		&self,

		Scheme: String,

		Query:Common::Workspace::DTO::Search::TextSearchQuery::SearchTextSearchQuery,

		Options:Common::Workspace::DTO::Search::TextSearchOptions::SearchTextSearchOptions,
	) -> Result<Value, Error_Common::ErrorCommon> {
		super::Search::InvokeTextSearchProvider::Fn(
			self,
			Scheme,
			Query,
			Options,
		)
		.await
	}

	/// Subscribes to tunnel changes.
	async fn OnDidChangeTunnels(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Subscriptions::OnDidChangeTunnels::Fn(self, ListenerHandle).await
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
