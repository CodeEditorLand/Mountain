//! # Mountain::RPC::CocoonService: tonic extension-host service
//!
//! ## Contract
//!
//! - `CocoonServiceImpl::new(<Environment>) -> Self`: creates the service with
//!   an empty operation registry.
//! - `RegisterOperation(<request_id>) -> CancellationToken` and
//!   `UnregisterOperation(<request_id>)`: track and release cancellable
//!   operations by id.
//! - `RunCancellable(<OperationName>, <Forward>) -> Option<T>`: races `Forward`
//!   against a fresh cancellation token and returns `None` when cancelled.
//! - `MUST` delegate each typed RPC trait method to its domain child module.
//! - `MUST` supersede every existing `CHANNEL_REGISTRY` entry when a new
//!   `open_channel_from_mountain` stream opens.
//! - Refuses virtual (`untitled:`, `output:`, `vscode-*:`, `extension*:`) and
//!   unknown URI schemes in `URIToPath` by returning `None` (mechanism:
//!   `Option`).
//!
//! ## Limits
//!
//! - Does not implement typed RPC behavior itself; each trait method is a
//!   one-line delegate to a domain child module.
//! - Does not guarantee end-to-end cancellation for typed `Provide*` requests;
//!   those proto requests carry no request id, so registered operation ids are
//!   Mountain-local.
//! - Does not keep stale channel senders across a Cocoon reconnect; a new
//!   stream drops them, so in-flight responses to the old stream are lost.
//!
//! Cohesive mechanism: `CocoonServiceImpl`, its helpers, the channel registry
//! and the `CocoonService` trait implementation share one operation/channel
//! state and call each other.

/// Authentication session and provider handlers.
pub mod Auth;

/// Generic notification dispatcher from Mountain to Cocoon.
pub mod GenericNotification;

/// Generic request dispatcher from Cocoon to Mountain.
pub mod GenericRequest;

/// Command registration, execution and unregistration handlers.
pub mod Command;

/// Debug adapter registration and debugging handlers.
pub mod Debug;

/// Extension listing, lookup and configuration handlers.
pub mod Extension;

/// File system operation handlers.
pub mod FileSystem;

/// Extension-host handshake, initialization and cancellation handlers.
pub mod Initialization;

/// Output channel handlers.
pub mod Output;

/// Language feature provider registration and request handlers.
pub mod Provider;

/// Save participant handler.
pub mod Save;

/// Source control provider and git execution handlers.
pub mod SCM;

/// Secret storage handlers.
pub mod Secret;

/// Detached inbound channel read pump.
pub mod SpawnChannelReadPump;

/// Task provider and execution handlers.
pub mod Task;

/// Terminal lifecycle and input handlers.
pub mod Terminal;

/// Tree view provider and children handlers.
pub mod TreeView;

/// Window, webview, message and progress handlers.
pub mod Window;

/// Workspace, document, save and configuration handlers.
pub mod Workspace;

use std::{
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use bbtree::BBTreeMap;
use async_trait::async_trait;
use Common::{
	Command::{Executor, Executor::Trait as _},
	LanguageFeature::{DTO::ProviderType, Registry},
	Secret::Provider::Trait as _,
	Terminal::Provider::Trait as _,
	UserInterface::{
		DTO::{InputBox, QuickPick, QuickPickItem},
		Provider::Trait as _,
	},
};
use serde_json::json;
use tokio::sync::mpsc;
use tonic::{Request, Response, Status};
use url::Url;
use Vine::Generated::cocoon_service_server::CocoonService;
use Vine::Generated::{
	// Service trait
	// Extended Language + Window + FS + Output + Task + Auth + Debug +
	// Extension types
	AppendOutputRequest,
	ApplyEditRequest,
	ApplyEditResponse,
	Argument,
	CancelOperationRequest,

	ClearOutputRequest,
	CloseTerminalRequest,
	CodeAction,

	CompletionItem,
	CopyFileRequest,
	CreateDirectoryRequest,
	CreateOutputChannelRequest,
	CreateOutputChannelResponse,
	CreateStatusBarItemRequest,
	CreateStatusBarItemResponse,
	CreateWebviewPanelRequest,
	CreateWebviewPanelResponse,
	DebugConfiguration,
	DeleteFileRequest,
	DeleteSecretRequest,
	DisposeOutputRequest,
	DisposeWebviewPanelRequest,
	// Common types
	Empty,
	ExecuteCommandRequest,
	ExecuteCommandResponse,
	ExecuteTaskRequest,
	ExecuteTaskResponse,
	ExtensionInfo,
	// Workspace Operations
	FindFilesRequest,
	FindFilesResponse,
	FindTextInFilesRequest,
	FindTextInFilesResponse,
	GenericNotification as GenericNotificationMsg,
	// Common generic types
	GenericRequest as GenericRequestMsg,
	GenericResponse,
	GetAllExtensionsResponse,
	GetAuthenticationSessionRequest,
	GetAuthenticationSessionResponse,
	GetConfigurationRequest,
	GetConfigurationResponse,
	GetExtensionRequest,
	GetExtensionResponse,
	// Secret Storage
	GetSecretRequest,
	GetSecretResponse,
	GetTreeChildrenRequest,
	GetTreeChildrenResponse,
	GitExecRequest,
	GitExecResponse,

	// Initialization
	InitExtensionHostRequest,

	Location,
	OnDidReceiveMessageRequest,

	OpenDocumentRequest,
	OpenDocumentResponse,
	OpenExternalRequest,
	// Terminal
	OpenTerminalRequest,
	// Save Participants
	ParticipateInSaveRequest,
	ParticipateInSaveResponse,
	Position,
	PostWebviewMessageRequest,
	ProvideCallHierarchyRequest,
	ProvideCallHierarchyResponse,
	ProvideCodeActionsRequest,
	ProvideCodeActionsResponse,
	ProvideCodeLensesRequest,
	ProvideCodeLensesResponse,
	ProvideCompletionItemsRequest,
	ProvideCompletionItemsResponse,
	ProvideDefinitionRequest,
	ProvideDefinitionResponse,
	ProvideDocumentFormattingRequest,
	ProvideDocumentFormattingResponse,
	ProvideDocumentHighlightsRequest,
	ProvideDocumentHighlightsResponse,
	ProvideDocumentRangeFormattingRequest,
	ProvideDocumentRangeFormattingResponse,
	ProvideDocumentSymbolsRequest,
	ProvideDocumentSymbolsResponse,
	ProvideFoldingRangesRequest,
	ProvideFoldingRangesResponse,
	ProvideHoverRequest,
	ProvideHoverResponse,
	ProvideInlayHintsRequest,
	ProvideInlayHintsResponse,
	ProvideInlineCompletionRequest,
	ProvideInlineCompletionResponse,
	ProvideLinkedEditingRangesRequest,
	ProvideLinkedEditingRangesResponse,
	ProvideOnTypeFormattingRequest,
	ProvideOnTypeFormattingResponse,
	ProvideReferencesRequest,
	ProvideReferencesResponse,
	ProvideRenameEditsRequest,
	ProvideRenameEditsResponse,
	ProvideSelectionRangesRequest,
	ProvideSelectionRangesResponse,
	ProvideSemanticTokensRequest,
	ProvideSemanticTokensResponse,
	ProvideSignatureHelpRequest,
	ProvideSignatureHelpResponse,
	ProvideTypeHierarchyRequest,
	ProvideTypeHierarchyResponse,
	ProvideWorkSpaceSymbolsRequest,
	ProvideWorkSpaceSymbolsResponse,
	Range,
	// File System
	ReadFileRequest,
	ReadFileResponse,
	ReaddirRequest,
	ReaddirResponse,
	RegisterAuthenticationProviderRequest,
	// Commands
	RegisterCommandRequest,
	// Debug
	RegisterDebugAdapterRequest,
	RegisterOnTypeFormattingProviderRequest,
	// Language Features
	RegisterProviderRequest,
	// SCM
	RegisterScmProviderRequest,
	RegisterSemanticTokensProviderRequest,
	RegisterSignatureHelpProviderRequest,
	RegisterTaskProviderRequest,
	// Tree View
	RegisterTreeViewProviderRequest,
	RenameFileRequest,
	ReportProgressRequest,
	ResizeTerminalRequest,
	RpcError,
	SaveAllRequest,
	SaveAllResponse,
	SetStatusBarTextRequest,
	SetWebviewHtmlRequest,
	ShowInputBoxRequest,
	ShowInputBoxResponse,
	ShowMessageRequest,
	ShowMessageResponse,
	ShowOutputRequest,
	ShowProgressRequest,
	ShowProgressResponse,
	ShowQuickPickRequest,
	ShowQuickPickResponse,
	// Window Operations
	ShowTextDocumentRequest,
	ShowTextDocumentResponse,
	SourceControlResourceState,
	StartDebuggingRequest,
	StartDebuggingResponse,

	StatRequest,
	StatResponse,
	StopDebuggingRequest,
	StoreSecretRequest,
	TerminalClosedNotification,
	TerminalDataNotification,

	TerminalInputRequest,
	TerminalOpenedNotification,
	TerminalProcessIdNotification,
	TerminateTaskRequest,
	TextDocumentSaveReason,
	TextEdit,
	TextEditForSave,

	TextMatch,
	TreeItem,

	UnregisterCommandRequest,

	UpdateConfigurationRequest,
	UpdateScmGroupRequest,
	UpdateWorkSpaceFoldersRequest,

	Uri,
	ViewColumn,

	WatchFileRequest,

	WorkspaceFolder,
	WriteFileRequest,

	on_did_receive_message_request,
	post_webview_message_request,
};
use lazy_static::lazy_static;
use tokio_stream::wrappers::ReceiverStream;

use crate::{
	ApplicationState::DTO::{
		ProviderRegistrationDTO::ProviderRegistrationDTO,
		WorkSpaceFolderStateDTO::WorkSpaceFolderStateDTO,
	},
	Environment::MountainEnvironment::MountainEnvironment,
};
// Import generated protobuf types
use crate::dev_log;

/// Monotonic counter for outbound channel slots in `CHANNEL_REGISTRY`.
/// Shared with
/// `Vine::Server::MountainVinegRPCService::open_channel_from_cocoon` so channel
/// ids stay unique across both stream directions.
pub(crate) static NextChannelID:AtomicU64 = AtomicU64::new(1);

/// Monotonic counter for cancellable provider operations registered in
/// `ActiveOperations`. The typed `Provide*` proto requests carry no request
/// id, so Mountain assigns a local one per forward; `cancel_operation` can
/// fire it once the caller learns the id (currently Mountain-local only).
static NextOperationID:AtomicU64 = AtomicU64::new(1);

lazy_static! {

	/// Process-wide map from channel_id → outbound `Envelope` sender.
	/// Callers that hold a channel_id can push frames back to the Cocoon
	/// peer over the bidirectional stream without touching the original
	/// `open_channel_from_mountain` future.
	pub(crate) static ref CHANNEL_REGISTRY:
		BBTreeMap<u64, mpsc::Sender<Vine::Generated::Envelope>> =
		BBTreeMap::new();
}

/// Implementation of the `CocoonService` gRPC server.
///
/// Dispatches all incoming requests from the Cocoon extension host sidecar
/// to the appropriate Mountain services.
#[derive(Clone)]
pub struct CocoonServiceImpl {
	/// Environment - Mountain environment providing access to all services.
	Environment:Arc<MountainEnvironment>,

	/// ActiveOperations - Registry of active operations keyed by request ID,
	/// each with a cancellation token for operation cancellation.
	ActiveOperations:Arc<BBTreeMap<u64, tokio_util::sync::CancellationToken>>,
}

impl CocoonServiceImpl {
	/// Creates a `CocoonServiceImpl` with an empty operation registry.
	pub fn new(Environment:Arc<MountainEnvironment>) -> Self {
		dev_log!("cocoon", "[CocoonService] New instance created");

		Self { ActiveOperations:Arc::new(BBTreeMap::new()), Environment }
	}

	/// Registers `request_id` and returns its cancellation token.
	pub async fn RegisterOperation(
		&self,

		request_id:u64,
	) -> tokio_util::sync::CancellationToken {
		let token = tokio_util::sync::CancellationToken::new();

		let _ = self.ActiveOperations.insert(request_id, token.clone());

		dev_log!(
			"cocoon",
			"[CocoonService] Registered operation {} for cancellation",
			request_id
		);

		token
	}

	/// Removes `request_id` from the active operation registry.
	pub async fn UnregisterOperation(&self, request_id:u64) {
		self.ActiveOperations.remove(&request_id);

		dev_log!(
			"cocoon",
			"[CocoonService] Unregistered operation {}",
			request_id
		);
	}

	/// Runs `Forward` under a fresh cancellation token and returns `None` when
	/// cancelled before completion.
	///
	/// The operation id comes from `NextOperationID` and is registered in
	/// `ActiveOperations`, the same map `Initialization::CancelOperation` fires
	/// tokens in. The operation is unregistered on both exit paths.
	///
	/// The typed `Provide*` proto requests carry no request id, so the
	/// registered id is Mountain-local; end-to-end renderer-driven cancellation
	/// would need the id threaded from the caller.
	pub async fn RunCancellable<T>(
		&self,

		OperationName:&str,

		Forward:impl std::future::Future<Output = T>,
	) -> Option<T> {
		let RequestID = NextOperationID.fetch_add(1, Ordering::Relaxed);

		let Token = self.RegisterOperation(RequestID).await;

		let Outcome = tokio::select! {
			_ = Token.cancelled() => {
				dev_log!(
					"cocoon",

					"[CocoonService] {} operation {} cancelled before completion",

					OperationName,

					RequestID
				);

				None
			},

			Output = Forward => Some(Output),
		};

		self.UnregisterOperation(RequestID).await;

		Outcome
	}

	/// Registers a language feature provider in
	/// `ApplicationState.Extension.ProviderRegistration`.
	///
	/// Converts the request fields into a `ProviderRegistrationDTO` and stores
	/// it under `handle`.
	fn RegisterProvider(
		&self,

		handle:u32,

		provider_type:ProviderType::Enum,

		language_selector:&str,

		extension_id:&str,
	) {
		// SideCarIdentifier = "cocoon-main" so FeatureMethods::invoke_provider
		// can route back via
		// Vine::Client::SendRequestToSideCar("cocoon-main", ...).
		// Selector stored as array so ProviderLookup::GetMatchingProvider's
		// `.as_array()` call finds the language entry: [{ "language":
		// "typescript" }].
		let dto = ProviderRegistrationDTO {
			ExtensionIdentifier:json!(extension_id),

			Handle:handle,

			Options:None,

			ProviderType:provider_type,

			Selector:json!([{ "language": language_selector }]),

			SideCarIdentifier:"cocoon-main".to_string(),
		};

		self.Environment
			.ApplicationState
			.Extension
			.ProviderRegistration
			.RegisterProvider(handle, dto);

		dev_log!(
			"cocoon",
			"[CocoonService] Provider {:?} registered: handle={}, language={}",
			provider_type,
			handle,
			language_selector
		);
	}

	/// Converts a `file://` URI or bare absolute path to a filesystem path.
	///
	/// Virtual schemes (`untitled:`, `output:`, `vscode-*:`, `extension*:`) and
	/// unknown schemes return `None`, as do an absent URI and an empty value.
	fn URIToPath(uri_opt:Option<&Uri>) -> Option<std::path::PathBuf> {
		let value = uri_opt?.value.as_str();

		if value.is_empty() {
			return None;
		}

		// Strip file:// prefix if present
		let path_str = match value.strip_prefix("file://") {
			Some(Stripped) => Stripped,

			_ => {
				if value.starts_with('/')
					|| (value.len() > 1
						&& value.as_bytes()[1] == b':'
						&& value.as_bytes()[0].is_ascii_alphabetic()
						&& value.len() > 2
						&& (value.as_bytes()[2] == b'\\'
							|| value.as_bytes()[2] == b'/'))
				{
					// Bare absolute path (Unix or Windows drive)
					value
				} else {
					match value.split_once(':') {
						Some((scheme, _)) => {
							// RFC 3986 scheme = ALPHA *( ALPHA / DIGIT / "+" /
							// "-" / "." )
							let is_scheme = scheme
								.as_bytes()
								.first()
								.is_some_and(|B| B.is_ascii_alphabetic())
								&& scheme.bytes().all(|B| {
									B.is_ascii_alphanumeric()
										|| B == b'+'
										|| B == b'-'
										|| B == b'.'
								});

							if !is_scheme {
								// Colon inside a bare relative path - treat as
								// a path
								value
							} else if matches!(scheme, "untitled" | "output")
								|| scheme.starts_with("vscode-")
								|| scheme.starts_with("extension")
							{
								dev_log!(
									"cocoon",
									"[CocoonService] UriToPath: virtual \
									 scheme '{}' has no filesystem path: {}",
									scheme,
									value
								);

								return None;
							} else {
								dev_log!(
									"cocoon",
									"warn: [CocoonService] UriToPath: unknown \
									 scheme '{}' - refusing to treat as disk \
									 path: {}",
									scheme,
									value
								);

								return None;
							}
						},

						_ => {
							// Bare relative path
							value
						},
					}
				}
			},
		};

		Some(std::path::PathBuf::from(path_str))
	}
}

#[async_trait]

impl CocoonService for CocoonServiceImpl {
	/// Outbound stream of `Envelope` frames for `open_channel_from_mountain`.
	type OpenChannelFromMountainStream = std::pin::Pin<
		Box<
			dyn tonic::codegen::tokio_stream::Stream<
					Item = Result<Vine::Generated::Envelope, tonic::Status>,
				> + Send
				+ 'static,
		>,
	>;

	/// Opens the bidirectional channel and returns the outbound `Envelope`
	/// stream.
	async fn open_channel_from_mountain(
		&self,

		request:tonic::Request<tonic::Streaming<Vine::Generated::Envelope>>,
	) -> Result<
		tonic::Response<Self::OpenChannelFromMountainStream>,
		tonic::Status,
	> {
		use futures_util::StreamExt;

		let ChannelID = NextChannelID.fetch_add(1, Ordering::Relaxed);

		let (OutTx, OutRx) = mpsc::channel::<Vine::Generated::Envelope>(1024);

		// A new open supersedes every existing channel for the Cocoon peer
		// (there is exactly one Cocoon sidecar): a restarted Cocoon leaves
		// stale registry entries whose senders route in-flight responses
		// into a dead stream. Drop the stored senders so registry pushes
		// only reach the new channel; each stale pump removes its own
		// (already-gone) entry when its inbound stream ends.
		let mut StaleChannelIDs:Vec<u64> = Vec::new();

		let _ = CHANNEL_REGISTRY.scan::<u64, ()>(.., |Key, _| {
			StaleChannelIDs.push(*Key);

			std::ops::ControlFlow::Continue(())
		});

		for StaleChannelID in StaleChannelIDs {
			if CHANNEL_REGISTRY.remove(&StaleChannelID).is_some() {
				dev_log!(
					"cocoon",
					"[CocoonService] open_channel_from_mountain channel_id={} \
					 drains stale channel_id={}",
					ChannelID,
					StaleChannelID
				);
			}
		}

		// Register the outbound sender so other subsystems can push frames
		// to this stream using the channel_id.
		let _ = CHANNEL_REGISTRY.insert(ChannelID, OutTx.clone());

		dev_log!(
			"cocoon",
			"[CocoonService] open_channel_from_mountain channel_id={}",
			ChannelID
		);

		// Detached read pump so this method returns the outbound stream
		// immediately and Cocoon can begin receiving frames.
		SpawnChannelReadPump::Fn(
			self.clone(),
			ChannelID,
			request.into_inner(),
			OutTx,
		);

		let OutboundStream = ReceiverStream::new(OutRx).map(|E| Ok(E));

		Ok(tonic::Response::new(Box::pin(OutboundStream)))
	}

	/// Process Mountain requests from Cocoon (generic request-response).
	/// Implementation in `GenericRequest::Dispatcher`.
	async fn process_mountain_request(
		&self,

		request:Request<GenericRequestMsg>,
	) -> Result<Response<GenericResponse>, Status> {
		return GenericRequest::Dispatcher::Fn(self, request).await;
	}

	/// Send Mountain notifications to Cocoon (generic fire-and-forget).
	/// Implementation in `GenericNotification::Dispatcher`.
	async fn send_mountain_notification(
		&self,

		request:Request<GenericNotificationMsg>,
	) -> Result<Response<Empty>, Status> {
		return GenericNotification::Dispatcher::Fn(self, request).await;
	}

	/// Cancels the operation identified by the request.
	async fn cancel_operation(
		&self,

		request:Request<CancelOperationRequest>,
	) -> Result<Response<Empty>, Status> {
		Initialization::CancelOperation::Fn(self, request.into_inner()).await
	}

	/// Runs the initial extension-host handshake.
	async fn initial_handshake(
		&self,

		request:Request<Empty>,
	) -> Result<Response<Empty>, Status> {
		Initialization::InitialHandshake::Fn(self, request.into_inner()).await
	}

	/// Initializes the extension host with the provided configuration.
	async fn init_extension_host(
		&self,

		request:Request<InitExtensionHostRequest>,
	) -> Result<Response<Empty>, Status> {
		Initialization::InitExtensionHost::Fn(self, request.into_inner()).await
	}

	/// Registers a Cocoon-contributed command.
	async fn register_command(
		&self,

		request:Request<RegisterCommandRequest>,
	) -> Result<Response<Empty>, Status> {
		Command::RegisterCommand::Fn(self, request.into_inner()).await
	}

	/// Executes a Cocoon-contributed command.
	async fn execute_contributed_command(
		&self,

		request:Request<ExecuteCommandRequest>,
	) -> Result<Response<ExecuteCommandResponse>, Status> {
		Command::ExecuteContributedCommand::Fn(self, request.into_inner()).await
	}

	/// Unregisters a Cocoon-contributed command.
	async fn unregister_command(
		&self,

		request:Request<UnregisterCommandRequest>,
	) -> Result<Response<Empty>, Status> {
		Command::UnregisterCommand::Fn(self, request.into_inner()).await
	}

	/// Registers a hover provider.
	async fn register_hover_provider(
		&self,

		request:Request<RegisterProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		Provider::RegisterHoverProvider::Fn(self, request.into_inner()).await
	}

	/// Requests hover information from the extension host.
	async fn provide_hover(
		&self,

		request:Request<ProvideHoverRequest>,
	) -> Result<Response<ProvideHoverResponse>, Status> {
		Provider::ProvideHover::Fn(self, request.into_inner()).await
	}

	/// Registers a completion item provider.
	async fn register_completion_item_provider(
		&self,

		request:Request<RegisterProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		Provider::RegisterCompletionItemProvider::Fn(self, request.into_inner())
			.await
	}

	/// Requests completion items from the extension host.
	async fn provide_completion_items(
		&self,

		request:Request<ProvideCompletionItemsRequest>,
	) -> Result<Response<ProvideCompletionItemsResponse>, Status> {
		Provider::ProvideCompletionItems::Fn(self, request.into_inner()).await
	}

	/// Registers a definition provider.
	async fn register_definition_provider(
		&self,

		request:Request<RegisterProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		Provider::RegisterDefinitionProvider::Fn(self, request.into_inner())
			.await
	}

	/// Requests definitions from the extension host.
	async fn provide_definition(
		&self,

		request:Request<ProvideDefinitionRequest>,
	) -> Result<Response<ProvideDefinitionResponse>, Status> {
		Provider::ProvideDefinition::Fn(self, request.into_inner()).await
	}

	/// Registers a reference provider.
	async fn register_reference_provider(
		&self,

		request:Request<RegisterProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		Provider::RegisterReferenceProvider::Fn(self, request.into_inner())
			.await
	}

	/// Requests references from the extension host.
	async fn provide_references(
		&self,

		request:Request<ProvideReferencesRequest>,
	) -> Result<Response<ProvideReferencesResponse>, Status> {
		Provider::ProvideReferences::Fn(self, request.into_inner()).await
	}

	/// Registers a code actions provider.
	async fn register_code_actions_provider(
		&self,

		request:Request<RegisterProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		Provider::RegisterCodeActionsProvider::Fn(self, request.into_inner())
			.await
	}

	/// Requests code actions from the extension host.
	async fn provide_code_actions(
		&self,

		request:Request<ProvideCodeActionsRequest>,
	) -> Result<Response<ProvideCodeActionsResponse>, Status> {
		Provider::ProvideCodeActions::Fn(self, request.into_inner()).await
	}

	/// Shows a text document in the editor.
	async fn show_text_document(
		&self,

		request:Request<ShowTextDocumentRequest>,
	) -> Result<Response<ShowTextDocumentResponse>, Status> {
		Window::ShowTextDocument::Fn(self, request.into_inner()).await
	}

	/// Shows an information message.
	async fn show_information_message(
		&self,

		request:Request<ShowMessageRequest>,
	) -> Result<Response<ShowMessageResponse>, Status> {
		Window::ShowInformationMessage::Fn(self, request.into_inner()).await
	}

	/// Shows a warning message.
	async fn show_warning_message(
		&self,

		request:Request<ShowMessageRequest>,
	) -> Result<Response<ShowMessageResponse>, Status> {
		Window::ShowWarningMessage::Fn(self, request.into_inner()).await
	}

	/// Shows an error message.
	async fn show_error_message(
		&self,

		request:Request<ShowMessageRequest>,
	) -> Result<Response<ShowMessageResponse>, Status> {
		Window::ShowErrorMessage::Fn(self, request.into_inner()).await
	}

	/// Creates a status bar item.
	async fn create_status_bar_item(
		&self,

		request:Request<CreateStatusBarItemRequest>,
	) -> Result<Response<CreateStatusBarItemResponse>, Status> {
		Window::CreateStatusBarItem::Fn(self, request.into_inner()).await
	}

	/// Updates a status bar item's text.
	async fn set_status_bar_text(
		&self,

		request:Request<SetStatusBarTextRequest>,
	) -> Result<Response<Empty>, Status> {
		Window::SetStatusBarText::Fn(self, request.into_inner()).await
	}

	/// Creates a webview panel.
	async fn create_webview_panel(
		&self,

		request:Request<CreateWebviewPanelRequest>,
	) -> Result<Response<CreateWebviewPanelResponse>, Status> {
		Window::CreateWebviewPanel::Fn(self, request.into_inner()).await
	}

	/// Sets a webview panel's HTML.
	async fn set_webview_html(
		&self,

		request:Request<SetWebviewHtmlRequest>,
	) -> Result<Response<Empty>, Status> {
		Window::SetWebviewHTML::Fn(self, request.into_inner()).await
	}

	/// Delivers a message received from a webview.
	async fn on_did_receive_message(
		&self,

		request:Request<OnDidReceiveMessageRequest>,
	) -> Result<Response<Empty>, Status> {
		Window::OnDidReceiveMessage::Fn(self, request.into_inner()).await
	}

	/// Posts a message to a webview.
	async fn post_webview_message(
		&self,

		request:Request<PostWebviewMessageRequest>,
	) -> Result<Response<Empty>, Status> {
		Window::PostWebviewMessage::Fn(self, request.into_inner()).await
	}

	/// Disposes a webview panel.
	async fn dispose_webview_panel(
		&self,

		request:Request<DisposeWebviewPanelRequest>,
	) -> Result<Response<Empty>, Status> {
		Window::DisposeWebviewPanel::Fn(self, request.into_inner()).await
	}

	/// Reads a file.
	async fn read_file(
		&self,

		request:Request<ReadFileRequest>,
	) -> Result<Response<ReadFileResponse>, Status> {
		FileSystem::ReadFile::Fn(self, request.into_inner()).await
	}

	/// Writes a file.
	async fn write_file(
		&self,

		request:Request<WriteFileRequest>,
	) -> Result<Response<Empty>, Status> {
		FileSystem::WriteFile::Fn(self, request.into_inner()).await
	}

	/// Returns file metadata.
	async fn stat(
		&self,

		request:Request<StatRequest>,
	) -> Result<Response<StatResponse>, Status> {
		FileSystem::Stat::Fn(self, request.into_inner()).await
	}

	/// Lists a directory.
	async fn readdir(
		&self,

		request:Request<ReaddirRequest>,
	) -> Result<Response<ReaddirResponse>, Status> {
		FileSystem::Readdir::Fn(self, request.into_inner()).await
	}

	/// Watches a file for changes.
	async fn watch_file(
		&self,

		request:Request<WatchFileRequest>,
	) -> Result<Response<Empty>, Status> {
		FileSystem::WatchFile::Fn(self, request.into_inner()).await
	}

	/// Finds files matching a pattern.
	async fn find_files(
		&self,

		request:Request<FindFilesRequest>,
	) -> Result<Response<FindFilesResponse>, Status> {
		FileSystem::FindFiles::Fn(self, request.into_inner()).await
	}

	/// Finds text matches in files.
	async fn find_text_in_files(
		&self,

		request:Request<FindTextInFilesRequest>,
	) -> Result<Response<FindTextInFilesResponse>, Status> {
		FileSystem::FindTextInFiles::Fn(self, request.into_inner()).await
	}

	/// Deletes a file.
	async fn delete_file(
		&self,

		request:Request<DeleteFileRequest>,
	) -> Result<Response<Empty>, Status> {
		FileSystem::DeleteFile::Fn(self, request.into_inner()).await
	}

	/// Renames a file.
	async fn rename_file(
		&self,

		request:Request<RenameFileRequest>,
	) -> Result<Response<Empty>, Status> {
		FileSystem::RenameFile::Fn(self, request.into_inner()).await
	}

	/// Copies a file.
	async fn copy_file(
		&self,

		request:Request<CopyFileRequest>,
	) -> Result<Response<Empty>, Status> {
		FileSystem::CopyFile::Fn(self, request.into_inner()).await
	}

	/// Creates a directory.
	async fn create_directory(
		&self,

		request:Request<CreateDirectoryRequest>,
	) -> Result<Response<Empty>, Status> {
		FileSystem::CreateDirectory::Fn(self, request.into_inner()).await
	}

	/// Opens a document.
	async fn open_document(
		&self,

		request:Request<OpenDocumentRequest>,
	) -> Result<Response<OpenDocumentResponse>, Status> {
		Workspace::OpenDocument::Fn(self, request.into_inner()).await
	}

	/// Saves all dirty documents.
	async fn save_all(
		&self,

		request:Request<SaveAllRequest>,
	) -> Result<Response<SaveAllResponse>, Status> {
		Workspace::SaveAll::Fn(self, request.into_inner()).await
	}

	/// Applies an edit to a document.
	async fn apply_edit(
		&self,

		request:Request<ApplyEditRequest>,
	) -> Result<Response<ApplyEditResponse>, Status> {
		Workspace::ApplyEdit::Fn(self, request.into_inner()).await
	}

	/// Updates a configuration value.
	async fn update_configuration(
		&self,

		request:Request<UpdateConfigurationRequest>,
	) -> Result<Response<Empty>, Status> {
		Workspace::UpdateConfiguration::Fn(self, request.into_inner()).await
	}

	/// Updates the workspace folder list.
	async fn update_work_space_folders(
		&self,

		request:Request<UpdateWorkSpaceFoldersRequest>,
	) -> Result<Response<Empty>, Status> {
		Workspace::UpdateWorkSpaceFolders::Fn(self, request.into_inner()).await
	}

	/// Opens a terminal.
	async fn open_terminal(
		&self,

		request:Request<OpenTerminalRequest>,
	) -> Result<Response<Empty>, Status> {
		Terminal::OpenTerminal::Fn(self, request.into_inner()).await
	}

	/// Sends input to a terminal.
	async fn terminal_input(
		&self,

		request:Request<TerminalInputRequest>,
	) -> Result<Response<Empty>, Status> {
		Terminal::TerminalInput::Fn(self, request.into_inner()).await
	}

	/// Closes a terminal.
	async fn close_terminal(
		&self,

		request:Request<CloseTerminalRequest>,
	) -> Result<Response<Empty>, Status> {
		Terminal::CloseTerminal::Fn(self, request.into_inner()).await
	}

	/// Records that a terminal opened.
	async fn accept_terminal_opened(
		&self,

		request:Request<TerminalOpenedNotification>,
	) -> Result<Response<Empty>, Status> {
		Terminal::AcceptTerminalOpened::Fn(self, request.into_inner()).await
	}

	/// Records that a terminal closed.
	async fn accept_terminal_closed(
		&self,

		request:Request<TerminalClosedNotification>,
	) -> Result<Response<Empty>, Status> {
		Terminal::AcceptTerminalClosed::Fn(self, request.into_inner()).await
	}

	/// Records a terminal's process id.
	async fn accept_terminal_process_id(
		&self,

		request:Request<TerminalProcessIdNotification>,
	) -> Result<Response<Empty>, Status> {
		Terminal::AcceptTerminalProcessID::Fn(self, request.into_inner()).await
	}

	/// Records terminal output data.
	async fn accept_terminal_process_data(
		&self,

		request:Request<TerminalDataNotification>,
	) -> Result<Response<Empty>, Status> {
		Terminal::AcceptTerminalProcessData::Fn(self, request.into_inner())
			.await
	}

	/// Resizes a terminal.
	async fn resize_terminal(
		&self,

		request:Request<ResizeTerminalRequest>,
	) -> Result<Response<Empty>, Status> {
		Terminal::ResizeTerminal::Fn(self, request.into_inner()).await
	}

	/// Registers a tree view provider.
	async fn register_tree_view_provider(
		&self,

		request:Request<RegisterTreeViewProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		TreeView::RegisterTreeViewProvider::Fn(self, request.into_inner()).await
	}

	/// Returns the children of a tree view item.
	async fn get_tree_children(
		&self,

		request:Request<GetTreeChildrenRequest>,
	) -> Result<Response<GetTreeChildrenResponse>, Status> {
		TreeView::GetTreeChildren::Fn(self, request.into_inner()).await
	}

	/// Registers a source control provider.
	async fn register_scm_provider(
		&self,

		request:Request<RegisterScmProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		SCM::RegisterSCMProvider::Fn(self, request.into_inner()).await
	}

	/// Updates a source control group.
	async fn update_scm_group(
		&self,

		request:Request<UpdateScmGroupRequest>,
	) -> Result<Response<Empty>, Status> {
		SCM::UpdateSCMGroup::Fn(self, request.into_inner()).await
	}

	/// Executes a git command.
	async fn git_exec(
		&self,

		request:Request<GitExecRequest>,
	) -> Result<Response<GitExecResponse>, Status> {
		SCM::GitExec::Fn(self, request.into_inner()).await
	}

	/// Registers a debug adapter.
	async fn register_debug_adapter(
		&self,

		request:Request<RegisterDebugAdapterRequest>,
	) -> Result<Response<Empty>, Status> {
		Debug::RegisterDebugAdapter::Fn(self, request.into_inner()).await
	}

	/// Starts a debugging session.
	async fn start_debugging(
		&self,

		request:Request<StartDebuggingRequest>,
	) -> Result<Response<StartDebuggingResponse>, Status> {
		Debug::StartDebugging::Fn(self, request.into_inner()).await
	}

	/// Stops a debugging session.
	async fn stop_debugging(
		&self,

		request:Request<StopDebuggingRequest>,
	) -> Result<Response<Empty>, Status> {
		Debug::StopDebugging::Fn(self, request.into_inner()).await
	}

	/// Runs save participants for a document.
	async fn participate_in_save(
		&self,

		request:Request<ParticipateInSaveRequest>,
	) -> Result<Response<ParticipateInSaveResponse>, Status> {
		Save::Fn(self, request.into_inner()).await
	}

	/// Reads a secret.
	async fn get_secret(
		&self,

		request:Request<GetSecretRequest>,
	) -> Result<Response<GetSecretResponse>, Status> {
		Secret::GetSecret::Fn(self, request.into_inner()).await
	}

	/// Stores a secret.
	async fn store_secret(
		&self,

		request:Request<StoreSecretRequest>,
	) -> Result<Response<Empty>, Status> {
		Secret::StoreSecret::Fn(self, request.into_inner()).await
	}

	/// Deletes a secret.
	async fn delete_secret(
		&self,

		request:Request<DeleteSecretRequest>,
	) -> Result<Response<Empty>, Status> {
		Secret::DeleteSecret::Fn(self, request.into_inner()).await
	}

	/// Registers a document highlight provider.
	async fn register_document_highlight_provider(
		&self,

		request:Request<RegisterProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		Provider::RegisterDocumentHighlightProvider::Fn(
			self,
			request.into_inner(),
		)
		.await
	}

	/// Requests document highlights.
	async fn provide_document_highlights(
		&self,

		request:Request<ProvideDocumentHighlightsRequest>,
	) -> Result<Response<ProvideDocumentHighlightsResponse>, Status> {
		Provider::ProvideDocumentHighlights::Fn(self, request.into_inner())
			.await
	}

	/// Registers a document symbol provider.
	async fn register_document_symbol_provider(
		&self,

		request:Request<RegisterProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		Provider::RegisterDocumentSymbolProvider::Fn(self, request.into_inner())
			.await
	}

	/// Requests document symbols.
	async fn provide_document_symbols(
		&self,

		request:Request<ProvideDocumentSymbolsRequest>,
	) -> Result<Response<ProvideDocumentSymbolsResponse>, Status> {
		Provider::ProvideDocumentSymbols::Fn(self, request.into_inner()).await
	}

	/// Registers a workspace symbol provider.
	async fn register_work_space_symbol_provider(
		&self,

		request:Request<RegisterProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		Provider::RegisterWorkSpaceSymbolProvider::Fn(
			self,
			request.into_inner(),
		)
		.await
	}

	/// Requests workspace symbols.
	async fn provide_work_space_symbols(
		&self,

		request:Request<ProvideWorkSpaceSymbolsRequest>,
	) -> Result<Response<ProvideWorkSpaceSymbolsResponse>, Status> {
		Provider::ProvideWorkSpaceSymbols::Fn(self, request.into_inner()).await
	}

	/// Registers a rename provider.
	async fn register_rename_provider(
		&self,

		request:Request<RegisterProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		Provider::RegisterRenameProvider::Fn(self, request.into_inner()).await
	}

	/// Requests rename edits.
	async fn provide_rename_edits(
		&self,

		request:Request<ProvideRenameEditsRequest>,
	) -> Result<Response<ProvideRenameEditsResponse>, Status> {
		Provider::ProvideRenameEdits::Fn(self, request.into_inner()).await
	}

	/// Registers a document formatting provider.
	async fn register_document_formatting_provider(
		&self,

		request:Request<RegisterProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		Provider::RegisterDocumentFormattingProvider::Fn(
			self,
			request.into_inner(),
		)
		.await
	}

	/// Requests document formatting edits.
	async fn provide_document_formatting(
		&self,

		request:Request<ProvideDocumentFormattingRequest>,
	) -> Result<Response<ProvideDocumentFormattingResponse>, Status> {
		Provider::ProvideDocumentFormatting::Fn(self, request.into_inner())
			.await
	}

	/// Registers a document range formatting provider.
	async fn register_document_range_formatting_provider(
		&self,

		request:Request<RegisterProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		Provider::RegisterDocumentRangeFormattingProvider::Fn(
			self,
			request.into_inner(),
		)
		.await
	}

	/// Requests document range formatting edits.
	async fn provide_document_range_formatting(
		&self,

		request:Request<ProvideDocumentRangeFormattingRequest>,
	) -> Result<Response<ProvideDocumentRangeFormattingResponse>, Status> {
		Provider::ProvideDocumentRangeFormatting::Fn(self, request.into_inner())
			.await
	}

	/// Registers an on-type formatting provider.
	async fn register_on_type_formatting_provider(
		&self,

		request:Request<RegisterOnTypeFormattingProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		Provider::RegisterOnTypeFormattingProvider::Fn(
			self,
			request.into_inner(),
		)
		.await
	}

	/// Requests on-type formatting edits.
	async fn provide_on_type_formatting(
		&self,

		request:Request<ProvideOnTypeFormattingRequest>,
	) -> Result<Response<ProvideOnTypeFormattingResponse>, Status> {
		Provider::ProvideOnTypeFormatting::Fn(self, request.into_inner()).await
	}

	/// Registers a signature help provider.
	async fn register_signature_help_provider(
		&self,

		request:Request<RegisterSignatureHelpProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		Provider::RegisterSignatureHelpProvider::Fn(self, request.into_inner())
			.await
	}

	/// Requests signature help.
	async fn provide_signature_help(
		&self,

		request:Request<ProvideSignatureHelpRequest>,
	) -> Result<Response<ProvideSignatureHelpResponse>, Status> {
		Provider::ProvideSignatureHelp::Fn(self, request.into_inner()).await
	}

	/// Registers a code lens provider.
	async fn register_code_lens_provider(
		&self,

		request:Request<RegisterProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		Provider::RegisterCodeLensProvider::Fn(self, request.into_inner()).await
	}

	/// Requests code lenses.
	async fn provide_code_lenses(
		&self,

		request:Request<ProvideCodeLensesRequest>,
	) -> Result<Response<ProvideCodeLensesResponse>, Status> {
		Provider::ProvideCodeLenses::Fn(self, request.into_inner()).await
	}

	/// Registers a folding range provider.
	async fn register_folding_range_provider(
		&self,

		request:Request<RegisterProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		Provider::RegisterFoldingRangeProvider::Fn(self, request.into_inner())
			.await
	}

	/// Requests folding ranges.
	async fn provide_folding_ranges(
		&self,

		request:Request<ProvideFoldingRangesRequest>,
	) -> Result<Response<ProvideFoldingRangesResponse>, Status> {
		Provider::ProvideFoldingRanges::Fn(self, request.into_inner()).await
	}

	/// Registers a selection range provider.
	async fn register_selection_range_provider(
		&self,

		request:Request<RegisterProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		Provider::RegisterSelectionRangeProvider::Fn(self, request.into_inner())
			.await
	}

	/// Requests selection ranges.
	async fn provide_selection_ranges(
		&self,

		request:Request<ProvideSelectionRangesRequest>,
	) -> Result<Response<ProvideSelectionRangesResponse>, Status> {
		Provider::ProvideSelectionRanges::Fn(self, request.into_inner()).await
	}

	/// Registers a semantic tokens provider.
	async fn register_semantic_tokens_provider(
		&self,

		request:Request<RegisterSemanticTokensProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		Provider::RegisterSemanticTokensProvider::Fn(self, request.into_inner())
			.await
	}

	/// Requests full semantic tokens.
	async fn provide_semantic_tokens_full(
		&self,

		request:Request<ProvideSemanticTokensRequest>,
	) -> Result<Response<ProvideSemanticTokensResponse>, Status> {
		Provider::ProvideSemanticTokensFull::Fn(self, request.into_inner())
			.await
	}

	/// Registers an inlay hints provider.
	async fn register_inlay_hints_provider(
		&self,

		request:Request<RegisterProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		Provider::RegisterInlayHintsProvider::Fn(self, request.into_inner())
			.await
	}

	/// Requests inlay hints.
	async fn provide_inlay_hints(
		&self,

		request:Request<ProvideInlayHintsRequest>,
	) -> Result<Response<ProvideInlayHintsResponse>, Status> {
		Provider::ProvideInlayHints::Fn(self, request.into_inner()).await
	}

	/// Registers a type hierarchy provider.
	async fn register_type_hierarchy_provider(
		&self,

		request:Request<RegisterProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		Provider::RegisterTypeHierarchyProvider::Fn(self, request.into_inner())
			.await
	}

	/// Requests type hierarchy supertypes.
	async fn provide_type_hierarchy_supertypes(
		&self,

		request:Request<ProvideTypeHierarchyRequest>,
	) -> Result<Response<ProvideTypeHierarchyResponse>, Status> {
		Provider::ProvideTypeHierarchySupertypes::Fn(self, request.into_inner())
			.await
	}

	/// Requests type hierarchy subtypes.
	async fn provide_type_hierarchy_subtypes(
		&self,

		request:Request<ProvideTypeHierarchyRequest>,
	) -> Result<Response<ProvideTypeHierarchyResponse>, Status> {
		Provider::ProvideTypeHierarchySubtypes::Fn(self, request.into_inner())
			.await
	}

	/// Registers a call hierarchy provider.
	async fn register_call_hierarchy_provider(
		&self,

		request:Request<RegisterProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		Provider::RegisterCallHierarchyProvider::Fn(self, request.into_inner())
			.await
	}

	/// Requests incoming call hierarchy calls.
	async fn provide_call_hierarchy_incoming_calls(
		&self,

		request:Request<ProvideCallHierarchyRequest>,
	) -> Result<Response<ProvideCallHierarchyResponse>, Status> {
		Provider::ProvideCallHierarchyIncomingCalls::Fn(
			self,
			request.into_inner(),
		)
		.await
	}

	/// Requests outgoing call hierarchy calls.
	async fn provide_call_hierarchy_outgoing_calls(
		&self,

		request:Request<ProvideCallHierarchyRequest>,
	) -> Result<Response<ProvideCallHierarchyResponse>, Status> {
		Provider::ProvideCallHierarchyOutgoingCalls::Fn(
			self,
			request.into_inner(),
		)
		.await
	}

	/// Registers a linked editing range provider.
	async fn register_linked_editing_range_provider(
		&self,

		request:Request<RegisterProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		Provider::RegisterLinkedEditingRangeProvider::Fn(
			self,
			request.into_inner(),
		)
		.await
	}

	/// Requests linked editing ranges.
	async fn provide_linked_editing_ranges(
		&self,

		request:Request<ProvideLinkedEditingRangesRequest>,
	) -> Result<Response<ProvideLinkedEditingRangesResponse>, Status> {
		Provider::ProvideLinkedEditingRanges::Fn(self, request.into_inner())
			.await
	}

	/// Registers an inline completion item provider.
	async fn register_inline_completion_item_provider(
		&self,

		request:Request<RegisterProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		// Registration: store handle + selector via `RegisterProvider` in
		// `ApplicationState.Extension.ProviderRegistration`. The generic
		// notification dispatcher already handles
		// `register_inline_completion_item_provider` coming via
		// SendCocoonNotification; this typed path is the proto-generated entry
		// point. NOTE: prost generates snake_case fields from the proto
		// definition.
		let Inner = request.into_inner();

		let Selector = Inner.language_selector.clone();

		let ExtID = Inner.extension_id.clone();

		self.RegisterProvider(
			Inner.handle,
			ProviderType::Enum::InlineCompletion,
			&Selector,
			&ExtID,
		);

		Ok(Response::new(Empty {}))
	}

	/// Requests inline completion items.
	async fn provide_inline_completion_items(
		&self,

		request:Request<ProvideInlineCompletionRequest>,
	) -> Result<Response<ProvideInlineCompletionResponse>, Status> {
		Provider::ProvideInlineCompletionItems::Fn(self, request.into_inner())
			.await
	}

	/// Shows a quick pick.
	async fn show_quick_pick(
		&self,

		request:Request<ShowQuickPickRequest>,
	) -> Result<Response<ShowQuickPickResponse>, Status> {
		Window::ShowQuickPick::Fn(self, request.into_inner()).await
	}

	/// Shows an input box.
	async fn show_input_box(
		&self,

		request:Request<ShowInputBoxRequest>,
	) -> Result<Response<ShowInputBoxResponse>, Status> {
		Window::ShowInputBox::Fn(self, request.into_inner()).await
	}

	/// Shows a progress notification.
	async fn show_progress(
		&self,

		request:Request<ShowProgressRequest>,
	) -> Result<Response<ShowProgressResponse>, Status> {
		Window::ShowProgress::Fn(self, request.into_inner()).await
	}

	/// Reports progress for an operation.
	async fn report_progress(
		&self,

		request:Request<ReportProgressRequest>,
	) -> Result<Response<Empty>, Status> {
		Window::ReportProgress::Fn(self, request.into_inner()).await
	}

	/// Opens a URI with the system handler.
	async fn open_external(
		&self,

		request:Request<OpenExternalRequest>,
	) -> Result<Response<Empty>, Status> {
		Window::OpenExternal::Fn(self, request.into_inner()).await
	}

	/// Creates an output channel.
	async fn create_output_channel(
		&self,

		request:Request<CreateOutputChannelRequest>,
	) -> Result<Response<CreateOutputChannelResponse>, Status> {
		Output::CreateOutputChannel::Fn(self, request.into_inner()).await
	}

	/// Appends text to an output channel.
	async fn append_output(
		&self,

		request:Request<AppendOutputRequest>,
	) -> Result<Response<Empty>, Status> {
		Output::AppendOutput::Fn(self, request.into_inner()).await
	}

	/// Clears an output channel.
	async fn clear_output(
		&self,

		request:Request<ClearOutputRequest>,
	) -> Result<Response<Empty>, Status> {
		Output::ClearOutput::Fn(self, request.into_inner()).await
	}

	/// Shows an output channel.
	async fn show_output(
		&self,

		request:Request<ShowOutputRequest>,
	) -> Result<Response<Empty>, Status> {
		Output::ShowOutput::Fn(self, request.into_inner()).await
	}

	/// Disposes an output channel.
	async fn dispose_output(
		&self,

		request:Request<DisposeOutputRequest>,
	) -> Result<Response<Empty>, Status> {
		Output::DisposeOutput::Fn(self, request.into_inner()).await
	}

	/// Registers a task provider.
	async fn register_task_provider(
		&self,

		request:Request<RegisterTaskProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		Task::RegisterTaskProvider::Fn(self, request.into_inner()).await
	}

	/// Executes a task.
	async fn execute_task(
		&self,

		request:Request<ExecuteTaskRequest>,
	) -> Result<Response<ExecuteTaskResponse>, Status> {
		Task::ExecuteTask::Fn(self, request.into_inner()).await
	}

	/// Terminates a running task.
	async fn terminate_task(
		&self,

		request:Request<TerminateTaskRequest>,
	) -> Result<Response<Empty>, Status> {
		Task::TerminateTask::Fn(self, request.into_inner()).await
	}

	/// Returns an authentication session for a provider.
	async fn get_authentication_session(
		&self,

		request:Request<GetAuthenticationSessionRequest>,
	) -> Result<Response<GetAuthenticationSessionResponse>, Status> {
		Auth::GetAuthenticationSession::Fn(self, request.into_inner()).await
	}

	/// Registers an authentication provider.
	async fn register_authentication_provider(
		&self,

		request:Request<RegisterAuthenticationProviderRequest>,
	) -> Result<Response<Empty>, Status> {
		Auth::RegisterAuthenticationProvider::Fn(self, request.into_inner())
			.await
	}

	/// Returns a single extension descriptor.
	async fn get_extension(
		&self,

		request:Request<GetExtensionRequest>,
	) -> Result<Response<GetExtensionResponse>, Status> {
		Extension::GetExtension::Fn(self, request.into_inner()).await
	}

	/// Returns all extension descriptors.
	async fn get_all_extensions(
		&self,

		request:Request<Empty>,
	) -> Result<Response<GetAllExtensionsResponse>, Status> {
		Extension::GetAllExtensions::Fn(self, request.into_inner()).await
	}

	/// Returns configuration for an extension scope.
	async fn get_configuration(
		&self,

		request:Request<GetConfigurationRequest>,
	) -> Result<Response<GetConfigurationResponse>, Status> {
		Extension::GetConfiguration::Fn(self, request.into_inner()).await
	}
}
