//! # LibraryMountain::RPC::CocoonService: tonic extension-host service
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

		// A `file://` URI is URI syntax, not a filesystem path: percent
		// escapes and the Windows `/C:/...` drive form must be decoded with
		// `Url::to_file_path`. Stripping the literal prefix left
		// `/C:/...`, which no Windows file API accepts.
		if value.starts_with("file://") {
			return Some(
				crate::IPC::URIComponents::FromFilePath::ToPath(value),
			);
		}

		Some(std::path::PathBuf::from(match value.strip_prefix("file://") {
			Some(_) => value,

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

							if !(scheme
								.as_bytes()
								.first()
								.is_some_and(|B| B.is_ascii_alphabetic())
								&& scheme.bytes().all(|B| {
									B.is_ascii_alphanumeric()

										|| B == b'+'
										|| B == b'-'
										|| B == b'.'
								})) {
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
		}))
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

		Ok(tonic::Response::new(Box::pin(
			ReceiverStream::new(OutRx).map(|E| Ok(E)),
		)))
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
}
