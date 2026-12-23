//! # LibraryMountain::Vine::Server::MountainVinegRPCService: incoming Cocoon calls
//!
//! ## Contract
//!
//! - `MountainVinegRPCService` implements the `MountainService` gRPC trait:
//!   `process_cocoon_request` (request-response, JSON parameters dispatched
//!   through `Track::SideCarRequest::DispatchSideCarRequest`),
//!   `send_cocoon_notification` (fire-and-forget, dispatches by method name)
//!   and `cancel_operation`; `open_channel_from_cocoon` carries bidirectional
//!   `Envelope` frames over the same paths.
//! - `send_cocoon_notification` dispatches the explicit notification atoms
//!   first; an unhandled method claimed by a Track domain
//!   (`EffectClaims::Domain`, exact spelling first, then the `$`-stripped Relay
//!   spelling) is routed through
//!   `Track::SideCarRequest::DispatchSideCarRequest` so MainContext-style
//!   `$onDid*` / `$accept*` / `$update*` / `$set*` / `$show*` / `$hide*` /
//!   `$dispose*` / `$register*` / `$unregister*` / `$provide*` notifications
//!   reach the same providers and Sky channels as their request counterparts.
//!   Only methods no domain claims are logged as `notif-drop` and emitted as
//!   `cocoon:<method>`.
//! - `Create(<ApplicationHandle>, <RunTime>) -> Self` builds the service and
//!   installs its request handler on `Vine::Multiplexer::Multiplexer`.
//! - `RegisterLanguageProvider(Handle, TypeName, Payload) -> bool` maps every
//!   `register_*` provider type to its `Common::LanguageFeature::DTO::
//!   ProviderType` variant and records it in
//!   `ApplicationState.Extension.ProviderRegistration`. Authentication
//!   selectors encode `[{"provider": id}]`, task selectors are wildcard and
//!   file-system selectors use the `scheme` field when present; every other
//!   type uses the caller's `languageSelector`/`language_selector` (default
//!   `[{"language":"*"}]`) and persists the payload's `options` object (or the
//!   whole payload when no `options` object is present) as `Options`, so
//!   semantic-token legends, trigger characters and edit kinds survive the gRPC
//!   registration path.
//! - `MUST` validate each request before dispatch: non-empty method name of at
//!   most 128 bytes and parameter payload of at most 4 MB (`ValidateRequest`).
//! - `MUST` register every validated request in `ActiveOperations` and
//!   unregister it on cancellation, completion and error paths so the map stays
//!   bounded by in-flight requests.
//! - `MUST` map failures to JSON-RPC error responses: `-32700` parse, `-32602`
//!   invalid params, `-32000` server failure, `-32004` not-found-like
//!   filesystem failure, `-32800` cancelled and `-32603` result serialization
//!   failure (mechanism: `match` on validation, parse and dispatch results).
//!
//! ## Limits
//!
//! - Does not authenticate or authorize callers; transport limits are set by
//!   the tonic server in `Initialize`.
//! - `send_cocoon_notification` returns `Ok(Empty)` for unhandled methods after
//!   logging and emitting `cocoon:<method>`; the caller gets no rejection for
//!   an unknown method name.
//! - Does not guarantee every notification method has a dedicated Mountain
//!   atom: only the Mountain-specific ones do; others are relayed, handled in
//!   the dispatcher, or routed through the Track fallback when a domain claims
//!   the method. Methods no domain claims are still dropped after logging.
use std::sync::Arc;

use bbtree::BBTreeMap;
use serde_json::{Value, json};
use tauri::AppHandle;
use tonic::{Request, Response, Status};
use Vine::Generated::{
	CancelOperationRequest,
	Empty,
	GenericNotification,
	GenericRequest,
	GenericResponse,
	RpcError as RPCError,
	mountain_service_server::MountainService,
};

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, Track, dev_log};

/// Configuration for MountainService
mod ServiceConfig {
	/// Maximum number of concurrent operations
	pub const MaxConcurrentOperations:usize = 50;

	/// Default timeout for operation cancellation
	pub const CancellationTimeoutMilliseconds:u64 = 5000;

	/// Maximum method name length
	pub const MaxMethodNameLength:usize = 128;
}

/// Implementation of the `MountainService` gRPC service.
/// Handles all incoming RPC calls from the Cocoon sidecar, validating
/// requests, dispatching to appropriate handlers, and returning responses
/// in the expected gRPC format.
#[derive(Clone)]
pub struct MountainVinegRPCService {
	/// Tauri application handle for VS Code integration
	ApplicationHandle:AppHandle,

	/// Application runtime containing core dependencies
	RunTime:Arc<ApplicationRunTime>,

	/// Registry of active operations with their cancellation tokens, keyed
	/// by the wire `RequestIdentifier`. `process_cocoon_request` registers
	/// every validated request that reaches dispatch and unregisters it on
	/// all exit paths, so the map stays bounded by in-flight requests;
	/// `cancel_operation` fires the token.
	ActiveOperations:Arc<BBTreeMap<u64, tokio_util::sync::CancellationToken>>,
}

impl MountainVinegRPCService {
	/// Accessor for Tauri `AppHandle` - used by the per-wire-method atoms
	/// in `Vine::Server::Notification::*` that need to emit
	/// `sky://` / `cocoon:*` events downstream. Kept as a thin read so the
	/// struct's fields can stay private; atoms should never mutate the
	/// handle, only `emit` through it.
	pub fn ApplicationHandle(&self) -> &AppHandle { &self.ApplicationHandle }

	/// Accessor for the shared `ApplicationRunTime`. Notification atoms
	/// reach `Environment.ApplicationState.*` (provider registry, extension
	/// registry, scheduler) through this. Clone from `Arc` when the atom
	/// needs to keep it across an `.await` boundary.
	pub fn RunTime(&self) -> &Arc<ApplicationRunTime> { &self.RunTime }
}

impl MountainVinegRPCService {
	/// Creates a new service and installs its reverse-RPC request handler on
	/// the Vine multiplexer.
	pub fn Create(
		ApplicationHandle:AppHandle,

		RunTime:Arc<ApplicationRunTime>,
	) -> Self {
		dev_log!("grpc", "[MountainVinegRPCService] New instance created");

		let Service = Self {
			ActiveOperations:Arc::new(BBTreeMap::new()),

			ApplicationHandle,

			RunTime,
		};

		// Inject the reverse-RPC request handler into the Vine multiplexer:
		// inbound `Payload::Request` frames on the streaming channel dispatch
		// through the same path as the unary `process_cocoon_request`.
		let HandlerService = Service.clone();

		Vine::Multiplexer::Multiplexer::InstallRequestHandler(Arc::new(
			move |RequestData:GenericRequest| {
				let Service = HandlerService.clone();

				Box::pin(async move {
					let RequestIdentifier = RequestData.request_identifier;

					match Service
						.process_cocoon_request(Request::new(RequestData))
						.await
					{
						Ok(gRPCResponse) => gRPCResponse.into_inner(),
						Err(Status) => {
							GenericResponse {
								error:Some(RPCError {
									code:Status.code() as i32,
									data:Vec::new(),
									message:Status.message().to_string(),
								}),
								request_identifier:RequestIdentifier,
								result:Vec::new(),
							}
						},
					}
				})
			},
		));

		Service
	}

	/// Registers an operation for potential cancellation.
	/// Call this only from handlers that will also call UnregisterOperation
	/// on both the success and error completion paths.
	/// # Parameters
	/// - `request_id`: The request identifier for the operation
	/// # Returns
	/// A cancellation token that can be used to cancel the operation
	pub async fn RegisterOperation(
		&self,

		request_id:u64,
	) -> tokio_util::sync::CancellationToken {
		let token = tokio_util::sync::CancellationToken::new();

		let _ = self.ActiveOperations.insert(request_id, token.clone());

		dev_log!(
			"grpc",
			"[MountainVinegRPCService] Registered operation {} for \
			 cancellation",
			request_id
		);

		token
	}

	/// Unregisters an operation after completion.
	/// Must be called on both success and error paths for any operation
	/// that called RegisterOperation.
	/// # Parameters
	/// - `request_id`: The request identifier to unregister
	pub async fn UnregisterOperation(&self, request_id:u64) {
		self.ActiveOperations.remove(&request_id);

		dev_log!(
			"grpc",
			"[MountainVinegRPCService] Unregistered operation {}",
			request_id
		);
	}

	/// Validates a generic request before processing.
	///
	/// # Errors
	///
	/// Returns `Status::invalid_argument` for an empty or overlong method name
	/// and `Status::resource_exhausted` for a parameter payload over 4 MB.
	fn ValidateRequest(&self, request:&GenericRequest) -> Result<(), Status> {
		if request.method.is_empty() {
			return Err(Status::invalid_argument(
				"Method name cannot be empty",
			));
		}

		if request.method.len() > ServiceConfig::MaxMethodNameLength {
			return Err(Status::invalid_argument(format!(
				"Method name exceeds maximum length of {} characters",
				ServiceConfig::MaxMethodNameLength
			)));
		}

		if request.parameter.len() > 4 * 1024 * 1024 {
			return Err(Status::resource_exhausted(
				"Request parameter size exceeds limit",
			));
		}

		Ok(())
	}

	/// Creates a JSON-RPC compliant error response.
	fn CreateErrorResponse(
		RequestIdentifier:u64,

		code:i32,

		message:String,

		data:Option<Vec<u8>>,
	) -> GenericResponse {
		GenericResponse {
			error:Some(RPCError { code, data:M!(data |> Default), message }),

			request_identifier:RequestIdentifier,

			result:vec![],
		}
	}

	/// Creates a successful JSON-RPC response.
	fn CreateSuccessResponse(
		RequestIdentifier:u64,

		result:&Value,
	) -> GenericResponse {
		let result_bytes = M!(Take_Ok(serde_json::to_vec(result), bytes, e, {
			dev_log!(
				"grpc",
				"error: [MountainVinegRPCService] Failed to serialize result: \
				 {}",
				e
			);

			return Self::CreateErrorResponse(
				RequestIdentifier,
				-32603,
				"Failed to serialize response".to_string(),
				None,
			);
		}));

		GenericResponse {
			error:None,

			request_identifier:RequestIdentifier,

			result:result_bytes,
		}
	}
}

/// Thin IPC provider that bridges Vine notifications to the gRPC client.
struct VineIPCProvider;

impl Vine::Host::IPCProvider for VineIPCProvider {
	fn SendRequest(
		&self,

		Channel:&str,

		Payload:serde_json::Value,
	) -> futures::future::BoxFuture<'_, Vine::Error::Result<serde_json::Value>>
	{
		let Channel = Channel.to_string();

		Box::pin(async move {
			crate::Vine::Client::SendRequest::Fn(
				&Channel,
				Channel.clone(),
				Payload,
				10_000,
			)
			.await
			.map_err(|E| Vine::Error::VineError::RPCError(format!("{:?}", E)))
		})
	}

	fn SendNotification(
		&self,

		Channel:&str,

		Method:&str,

		Payload:serde_json::Value,
	) {
		let Channel = Channel.to_string();

		let Method = Method.to_string();

		tauri::async_runtime::spawn(async move {
			let _ = crate::Vine::Client::SendNotification::Fn(
				Channel, Method, Payload,
			)
			.await;
		});
	}
}

impl Vine::Host::ApplicationStateAccess for MountainVinegRPCService {
	fn EmbedderName(&self) -> &'static str { crate::TauriConfig::ProductName }
}

impl Vine::Host::VineHost for MountainVinegRPCService {
	fn ApplicationState(&self) -> &dyn Vine::Host::ApplicationStateAccess {
		self
	}

	fn EmitToRenderer(&self, Channel:&str, Payload:serde_json::Value) {
		let _ = crate::Transport::RendererAdapter::Emit_On(
			&self.ApplicationHandle,
			Channel,
			Payload,
		);
	}

	fn RendererEmitter(&self) -> Arc<dyn Vine::Host::RendererEmitter> {
		Arc::new(crate::Vine::Server::VineHostImpl::TauriRendererEmitter::New(
			self.ApplicationHandle.clone(),
		))
	}

	fn IPCProvider(&self) -> Arc<dyn Vine::Host::IPCProvider> {
		Arc::new(VineIPCProvider)
	}

	fn UnregisterProvider(&self, Handle:u32) {
		self.RunTime
			.Environment
			.ApplicationState
			.Extension
			.ProviderRegistration
			.LanguageProviders
			.remove(&u64::from(Handle));
	}

	fn RegisterCommandInRegistry(
		&self,

		CommandID:&str,

		SideCarIdentifier:&str,
	) {
		use tauri::Wry;

		use crate::Environment::CommandProvider::CommandHandler;

		self.RunTime
			.Environment
			.ApplicationState
			.Extension
			.Registry
			.RegisterCommand(
				CommandID.to_string(),
				CommandHandler::<Wry>::Proxied {
					CommandIdentifier:CommandID.to_string(),
					SideCarIdentifier:SideCarIdentifier.to_string(),
				},
			);
	}

	fn UnregisterCommandInRegistry(&self, CommandID:&str) {
		self.RunTime
			.Environment
			.ApplicationState
			.Extension
			.Registry
			.CommandRegistry
			.remove(CommandID);
	}

	fn SpawnSendTextToTerminal(&self, TerminalID:u64, Text:String) {
		let RunTime = self.RunTime.clone();

		tauri::async_runtime::spawn(async move {
			let _ = crate::IPC::WindServiceHandlers::Terminal::TerminalSendText::Fn(
				RunTime,

				vec![serde_json::json!(TerminalID), serde_json::json!(Text)],
			)
			.await;
		});
	}

	fn SpawnDisposeTerminal(&self, TerminalID:u64) {
		let RunTime = self.RunTime.clone();

		tauri::async_runtime::spawn(async move {
			let _ =
				crate::IPC::WindServiceHandlers::Terminal::TerminalDispose::Fn(
					RunTime,
					vec![serde_json::json!(TerminalID)],
				)
				.await;
		});
	}

	fn CreateTerminal<'a>(
		&'a self,

		Options:&'a serde_json::Value,
	) -> futures::future::BoxFuture<'a, Option<serde_json::Value>> {
		use Common::{
			Environment::Requires::Trait as _,
			Terminal,
			Terminal::Provider::Trait as _,
		};

		let Options = Options.clone();

		let Environment = self.RunTime.Environment.clone();

		Box::pin(async move {
			let Provider:Arc<dyn Terminal::Provider::Trait> =
				Environment.Require();

			Provider.CreateTerminal(Options).await.ok()
		})
	}

	fn RegisterSCMInRegistry(
		&self,

		Handle:u32,

		SCMID:&str,

		Label:&str,

		_ExtID:&str,
	) {
		use Common::SourceControlManagement::DTO::Provider;

		let Dto = Provider::Struct {
			AcceptInputCommand:None,

			CommitTemplate:None,

			Count:None,

			Handle,

			Identifier:SCMID.to_string(),

			InputBox:None,

			Label:Label.to_string(),

			RootURI:None,
		};

		let _ = self
			.RunTime
			.Environment
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementProviders
			.insert(u64::from(Handle), Dto);
	}

	fn CreateSourceControl<'a>(
		&'a self,

		Payload:serde_json::Value,
	) -> futures::future::BoxFuture<'a, ()> {
		use Common::{
			Environment::Requires::Trait as _,
			SourceControlManagement,
		};

		let Environment = self.RunTime.Environment.clone();

		Box::pin(async move {
			let Provider:Arc<dyn SourceControlManagement::Provider::Trait> =
				Environment.Require();

			let _ = Provider.CreateSourceControl(Payload).await;
		})
	}

	fn UpdateSourceControlGroup<'a>(
		&'a self,

		SCMHandle:u32,

		Payload:serde_json::Value,
	) -> futures::future::BoxFuture<'a, ()> {
		use Common::{
			Environment::Requires::Trait as _,
			SourceControlManagement,
		};

		let Environment = self.RunTime.Environment.clone();

		Box::pin(async move {
			let Provider:Arc<dyn SourceControlManagement::Provider::Trait> =
				Environment.Require();

			let _ = Provider.UpdateSourceControlGroup(SCMHandle, Payload).await;
		})
	}

	fn RegisterLanguageProvider(
		&self,

		Handle:u32,

		TypeName:&str,

		Payload:&serde_json::Value,
	) -> bool {
		use Common::LanguageFeature::DTO::ProviderType;

		use crate::ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO;

		let ProvType = Compositional::Lookup! {
			Match: TypeName,

			Rows: {
				"hover" => ProviderType::Enum::Hover,

				"completion" | "completion_item" => ProviderType::Enum::Completion,

				"signature_help" => ProviderType::Enum::SignatureHelp,

				"definition" => ProviderType::Enum::Definition,

				"type_definition" => ProviderType::Enum::TypeDefinition,

				"implementation" => ProviderType::Enum::Implementation,

				"reference" | "references" => ProviderType::Enum::References,

				"document_symbol" | "document_symbols" => ProviderType::Enum::DocumentSymbol,

				"workspace_symbol" | "workspace_symbols" => ProviderType::Enum::WorkspaceSymbol,

				"code_action" | "code_actions" => ProviderType::Enum::CodeAction,

				"code_lens" => ProviderType::Enum::CodeLens,

				"document_highlight" => ProviderType::Enum::DocumentHighlight,

				"document_formatting" => ProviderType::Enum::DocumentFormatting,

				"document_range_formatting" => ProviderType::Enum::DocumentRangeFormatting,

				"on_type_formatting" => ProviderType::Enum::OnTypeFormatting,

				"rename" => ProviderType::Enum::Rename,

				"folding_range" => ProviderType::Enum::FoldingRange,

				"selection_range" => ProviderType::Enum::SelectionRange,

				"semantic_tokens" => ProviderType::Enum::SemanticTokens,

				"inline_completion" | "inline_completions" | "inline_completion_item" => ProviderType::Enum::InlineCompletion,

				"document_link" => ProviderType::Enum::DocumentLink,

				"color" => ProviderType::Enum::Color,

				"declaration" => ProviderType::Enum::Declaration,

				"inlay_hints" => ProviderType::Enum::InlayHint,

				"type_hierarchy" => ProviderType::Enum::TypeHierarchy,

				"call_hierarchy" => ProviderType::Enum::CallHierarchy,

				"linked_editing_range" => ProviderType::Enum::LinkedEditingRange,

				"evaluatable_expression" => ProviderType::Enum::EvaluatableExpression,

				"inline_values" => ProviderType::Enum::InlineValues,

				"inline_edit" => ProviderType::Enum::InlineEdit,

				"mapped_edits" => ProviderType::Enum::MappedEdits,

				"multi_document_highlight" => ProviderType::Enum::MultiDocumentHighlight,

				"document_drop_edit" => ProviderType::Enum::DocumentDropEdit,

				"document_paste_edit" => ProviderType::Enum::DocumentPasteEdit,

				"notebook_content" => ProviderType::Enum::NotebookContent,

				"notebook_serializer" => ProviderType::Enum::NotebookSerializer,

				"remote_authority_resolver" => ProviderType::Enum::RemoteAuthorityResolver,

				"resource_label_formatter" => ProviderType::Enum::ResourceLabelFormatter,

				"terminal_link" => ProviderType::Enum::TerminalLink,

				"terminal_profile" => ProviderType::Enum::TerminalProfile,

				"text_document_content" => ProviderType::Enum::TextDocumentContent,

				"uri_handler" => ProviderType::Enum::URIHandler,

				"external_uri_opener" => ProviderType::Enum::ExternalURIOpener,

				"file_decoration" => ProviderType::Enum::FileDecoration,

				"file_system" => ProviderType::Enum::FileSystem,

				"authentication" => ProviderType::Enum::Authentication,

				"task" => ProviderType::Enum::Task,

				"debug_adapter" => ProviderType::Enum::DebugAdapter,

				"debug_configuration" => ProviderType::Enum::DebugConfiguration,

				"document_range_semantic_tokens" => ProviderType::Enum::DocumentRangeSemanticTokens,

				"new_symbol_names" => ProviderType::Enum::NewSymbolNames,

				"structural_diff" => ProviderType::Enum::StructuralDiff,

				"tree_view" => ProviderType::Enum::TreeView,
			},

			Fallback: return false,
		};

		// Authentication and task providers carry their identity in dedicated
		// fields rather than a language selector. Build the same selector and
		// options shapes the typed handlers use so `GetAuthenticationSession`
		// (which matches `[{"provider": id}]`) and task dispatch find them.
		let (Selector, Options) = match ProvType {
			ProviderType::Enum::Authentication => {
				let ProviderID = M!(Alias_Valued(
					Payload,
					"id",
					"providerId",
					serde_json::json!("")
				));

				(
					serde_json::json!([{ "provider": ProviderID }]),
					Some(serde_json::json!({
						"label": M!(Alias_Valued(
							Payload,

							"label",

							"label",

							serde_json::json!("")
						)),
						"supportsMultipleAccounts": M!(Alias_Valued(
							Payload,

							"supportsMultipleAccounts",

							"supports_multiple_accounts",

							serde_json::json!(false)
						)),
					})),
				)
			},

			ProviderType::Enum::Task => {
				let TaskType = M!(Alias_Valued(
					Payload,
					"type",
					"type",
					serde_json::json!("")
				));

				(
					serde_json::json!([{ "language": "*" }]),
					Some(serde_json::json!({ "type": TaskType })),
				)
			},

			ProviderType::Enum::FileSystem => {
				let Scheme = M!(Alias_Valued(
					Payload,
					"scheme",
					"scheme",
					serde_json::json!("")
				));

				let Selector = match Scheme.as_str() {
					Some(Text) if !Text.is_empty() => {
						serde_json::json!([{ "scheme": Text }])
					},

					_ => serde_json::json!([{ "language": "*" }]),
				};

				(Selector, Some(serde_json::json!({ "scheme": Scheme })))
			},

			_ => {
				let Selector = M!(Alias_Valued(
					Payload,
					"languageSelector",
					"language_selector",
					serde_json::json!([{"language":"*"}])
				));

				// Persist the sender's registration options so semantic-token
				// legends, trigger characters and edit kinds survive the gRPC
				// registration path instead of being dropped.
				let Options = match Payload.get("options") {
					Some(Options) if !Options.is_null() => {
						Some(Options.clone())
					},

					_ => Some(Payload.clone()),
				};

				(Selector, Options)
			},
		};

		let Dto = ProviderRegistrationDTO {
			ExtensionIdentifier:M!(Alias_Valued(
				Payload,
				"extensionId",
				"extension_id",
				serde_json::Value::Null
			)),

			Handle,

			Options,

			ProviderType:ProvType,

			Selector,

			SideCarIdentifier:"cocoon-main".to_string(),
		};

		self.RunTime
			.Environment
			.ApplicationState
			.Extension
			.ProviderRegistration
			.RegisterProvider(Handle, Dto);

		true
	}

	fn UpdateSCMGroupMarkers(
		&self,

		SCMHandle:u32,

		GroupID:&str,

		ResourceStates:&serde_json::Value,
	) {
		crate::Vine::Server::VineHostImpl::UpdateSCMGroupMarkers(
			&self.RunTime,
			SCMHandle,
			GroupID,
			ResourceStates,
		);
	}
}

#[tonic::async_trait]
impl MountainService for MountainVinegRPCService {
	type OpenChannelFromCocoonStream = std::pin::Pin<
		Box<
			dyn tonic::codegen::tokio_stream::Stream<
					Item = Result<Vine::Generated::Envelope, tonic::Status>,
				> + Send
				+ 'static,
		>,
	>;

	/// Opens a bidirectional streaming channel from Cocoon.
	///
	/// Each inbound `Envelope` routes the same way as its unary counterpart:
	/// `Notification` to `send_cocoon_notification`; `Request` to
	/// `process_cocoon_request` with the response pushed back via `OutTx`;
	/// `Response` logged and ignored; `Cancel` to `cancel_operation`. The
	/// outbound sender registers in `RPC::CocoonService::CHANNEL_REGISTRY`
	/// under a process-unique channel id so other subsystems can push frames
	/// to the Cocoon peer over this stream.
	async fn open_channel_from_cocoon(
		&self,

		request:tonic::Request<tonic::Streaming<Vine::Generated::Envelope>>,
	) -> Result<tonic::Response<Self::OpenChannelFromCocoonStream>, tonic::Status>
	{
		use futures_util::StreamExt;

		let ChannelID = crate::RPC::CocoonService::NextChannelID
			.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

		let (OutTx, OutRx) =
			tokio::sync::mpsc::channel::<Vine::Generated::Envelope>(1024);

		let _ = crate::RPC::CocoonService::CHANNEL_REGISTRY
			.insert(ChannelID, OutTx.clone());

		dev_log!(
			"grpc",
			"[MountainVinegRPCService] open_channel_from_cocoon channel_id={}",
			ChannelID
		);

		SpawnCocoonChannelReadPump(
			self.clone(),
			ChannelID,
			request.into_inner(),
			OutTx,
		);

		Ok(tonic::Response::new(Box::pin(
			tokio_stream::wrappers::ReceiverStream::new(OutRx).map(Ok),
		)))
	}

	/// Handles generic request-response RPCs from Cocoon.
	/// Every request registers a cancellation token in `ActiveOperations`
	/// keyed by the wire `RequestIdentifier` (allocated by Cocoon's
	/// `generateRequestID`). `cancel_operation` fires the token; the dispatch
	/// future is raced against it with `tokio::select!`, so a
	/// `CancelOperation` from Cocoon aborts the in-flight dispatch and
	/// returns a `-32800` (request cancelled) error response. The entry is
	/// unregistered on every exit path, so the map stays bounded by the
	/// number of in-flight requests.
	async fn process_cocoon_request(
		&self,

		request:Request<GenericRequest>,
	) -> Result<Response<GenericResponse>, Status> {
		let RequestData = request.into_inner();

		let MethodName = RequestData.method.clone();

		let RequestIdentifier = RequestData.request_identifier;

		let ReceiveInstant = std::time::Instant::now();

		dev_log!(
			"grpc-verbose",
			"[MountainVinegRPCService] recv id={} method={} size={}B",
			RequestIdentifier,
			MethodName,
			RequestData.parameter.len()
		);

		let IsHotRPC = matches!(
			MethodName.as_str(),
			"$tree:register"
				| "tree.register"
				| "Configuration.Inspect"
				| "Command.Execute"
		);

		if IsHotRPC {
			dev_log!(
				"rpc-latency",
				"[LandFix:RPC] grpc-recv method={} id={} size={} t_ns={}",
				MethodName,
				RequestIdentifier,
				RequestData.parameter.len(),
				std::time::SystemTime::now()
					.duration_since(std::time::UNIX_EPOCH)
					.map(|D| D.as_nanos())
					.unwrap_or(0)
			);
		}

		match self.ValidateRequest(&RequestData) {
			Err(status) => {
				dev_log!(
					"grpc",
					"warn: [MountainVinegRPCService] Request validation \
					 failed: {}",
					status
				);

				let ErrorData = serde_json::to_vec(
					&json!({ "detail": status.message(), "method": &MethodName }),
				)
				.ok();

				return Ok(Response::new(Self::CreateErrorResponse(
					RequestIdentifier,
					-32602,
					status.message().to_string(),
					ErrorData,
				)));
			},

			Ok(_) => {},
		}

		// Skip the serde parse (and its `Value` tree allocation) for the
		// empty / trivially-empty parameter payloads that fire-and-forget
		// and parameterless methods send. Full per-method lazy
		// deserialization would require threading raw bytes through
		// `DispatchSideCarRequest`.
		let ParametersValue:Value = match RequestData.parameter.as_slice() {
			b"" | b"null" => Value::Null,

			b"{}" => Value::Object(serde_json::Map::new()),

			_ => {
				M!(Take_Ok(
					serde_json::from_slice(&RequestData.parameter),
					v,
					e,
					{
						let msg = format!(
							"Failed to deserialize parameters for method \
							 '{}': {}",
							MethodName, e
						);

						dev_log!("grpc", "error: {}", msg);

						let ErrorData = serde_json::to_vec(
							&json!({ "method": &MethodName, "detail": e.to_string() }),
						)
						.ok();

						return Ok(Response::new(Self::CreateErrorResponse(
							RequestIdentifier,
							-32700,
							msg,
							ErrorData,
						)));
					}
				))
			},
		};

		// Register this request so `cancel_operation` can abort it: Cocoon's
		// `MountainClientService.cancelOperation(requestIdentifier)` sends
		// the same wire id, the lookup fires this token, and the `select!`
		// below drops the in-flight dispatch future.
		let CancellationToken = self.RegisterOperation(RequestIdentifier).await;

		let DispatchFuture = Track::SideCarRequest::DispatchSideCarRequest(
			self.ApplicationHandle.clone(),
			self.RunTime.clone(),
			"cocoon-main",
			MethodName.clone(),
			ParametersValue,
		);

		let DispatchResult = tokio::select! {
			_ = CancellationToken.cancelled() => {
				self.UnregisterOperation(RequestIdentifier).await;

				dev_log!(
					"grpc",

					"[MountainVinegRPCService] Request [ID: {}] '{}' cancelled before completion",

					RequestIdentifier,

					MethodName
				);

				let ErrorData = serde_json::to_vec(
					&json!({ "method": &MethodName, "detail": "cancelled via CancelOperation" }),
				)
				.ok();

				return Ok(Response::new(Self::CreateErrorResponse(
					RequestIdentifier,

					-32800,

					format!("Request '{}' cancelled", MethodName),

					ErrorData,
				)));
			},

			Result_ = DispatchFuture => Result_,
		};

		self.UnregisterOperation(RequestIdentifier).await;

		match DispatchResult {
			Ok(SuccessfulResult) => {
				if IsHotRPC {
					dev_log!(
						"rpc-latency",
						"[LandFix:RPC] dispatched method={} id={} elapsed={}ms",
						MethodName,
						RequestIdentifier,
						ReceiveInstant.elapsed().as_millis()
					);
				}

				dev_log!(
					"grpc-verbose",
					"[MountainVinegRPCService] Request [ID: {}] completed \
					 successfully",
					RequestIdentifier
				);

				Ok(Response::new(Self::CreateSuccessResponse(
					RequestIdentifier,
					&SuccessfulResult,
				)))
			},

			Err(ErrorString) => {
				let LowerError = ErrorString.to_lowercase();

				let LooksLike404 = (MethodName == "FileSystem.ReadFile"
					|| MethodName == "FileSystem.Stat"
					|| MethodName == "FileSystem.ReadDirectory")
					&& (LowerError.contains("resource not found")
						|| LowerError.contains("not found")
						|| LowerError.contains("enoent")
						|| LowerError.contains("no such file or directory")
						|| LowerError.contains("entity not found")
						|| LowerError.contains("os error 2")
						|| LowerError.contains(
							"path is outside of the registered workspace",
						)
						|| LowerError
							.contains("permission denied for operation")
						|| LowerError.contains("workspace is not trusted"));

				if LooksLike404 {
					dev_log!(
						"grpc-verbose",
						"[LandFix:MountainVinegRPC] Request [ID: {}] {} 404 \
						 (benign): {}",
						RequestIdentifier,
						MethodName,
						ErrorString
					);
				} else {
					dev_log!(
						"grpc",
						"error: [MountainVinegRPCService] Request [ID: {}] \
						 failed: {}",
						RequestIdentifier,
						ErrorString
					);
				}

				let ErrorCode = if LooksLike404 { -32004 } else { -32000 };

				let ErrorData = serde_json::to_vec(
					&json!({ "detail": &ErrorString, "method": &MethodName }),
				)
				.ok();

				Ok(Response::new(Self::CreateErrorResponse(
					RequestIdentifier,
					ErrorCode,
					ErrorString,
					ErrorData,
				)))
			},
		}
	}

	/// Handles fire-and-forget notifications from Cocoon by method name.
	async fn send_cocoon_notification(
		&self,

		request:Request<GenericNotification>,
	) -> Result<Response<Empty>, Status> {
		let NotificationData = request.into_inner();

		let MethodName = NotificationData.method;

		dev_log!(
			"grpc-verbose",
			"[MountainVinegRPCService] Received gRPC Notification: Method='{}'",
			MethodName
		);

		if MethodName.is_empty() {
			dev_log!(
				"grpc",
				"warn: [MountainVinegRPCService] Received notification with \
				 empty method name"
			);

			return Err(Status::invalid_argument(
				"Method name cannot be empty",
			));
		}

		let Parameter:Value = if NotificationData.parameter.is_empty() {
			Value::Null
		} else {
			serde_json::from_slice(&NotificationData.parameter)
				.unwrap_or(Value::Null)
		};

		Compositional::Lookup! {
			Match: MethodName.as_str(),

			Rows: {
				"extensionHostMessage" => {
					Vine::Server::Notification::Support::RelayToSky::Fn(
						self,

						"cocoon:extensionHostReply",

						&Parameter,

						"",

						"",
					);
				},

				"ExtensionActivated" => {
					Vine::Server::Notification::Support::RelayToSky::Fn(
						self,

						"cocoon:extensionActivated",

						&Parameter,

						"",

						"",
					);
				},

				"ExtensionDeactivated" => {
					dev_log!(
						"grpc",

						"[Extension] deactivated id={}",

						M!(Parameter |> Key("extensionId") |> Texted |> Or("?"))
					);
				},

				"WebviewReady" => {
					let Handle =
						M!(Parameter |> Key("handle") |> Texted |> Or("?"));

					let ViewType =
						M!(Parameter |> Key("viewType") |> Texted |> Or("?"));

					dev_log!(
						"grpc",

						"[Webview] ready handle={} viewType={}",

						Handle,

						ViewType
					);

					// Mark the webview ready in WebviewProvider state.
					let _ = self
						.RunTime
						.Environment
						.ApplicationState
						.Feature
						.Webviews
						.MarkReady(&Handle);

					// Emit sky://webview/ready so the workbench can react.
					let Payload = serde_json::json!({ "handle": Handle, "viewType": ViewType });

					let _ = crate::Transport::RendererAdapter::Emit_On(
						&self.ApplicationHandle,

						"sky://webview/ready",

						Payload,
					);
				},

				"progress.start" => {
					Vine::Server::Notification::ProgressStart::Fn(
						self, &Parameter,
					)
					.await;
				},

				"progress.report" => {
					Vine::Server::Notification::ProgressReport::Fn(
						self, &Parameter,
					)
					.await;
				},

				"progress.end" => {
					Vine::Server::Notification::ProgressEnd::Fn(self, &Parameter)
						.await;
				},

				"languages.setDocumentLanguage" => {
					Vine::Server::Notification::Support::RelayToSky::Fn(
						self,

						"sky://languages/setDocumentLanguage",

						&Parameter,

						"grpc",

						"",
					);
				},

				"workspace.applyEdit" => {
					Vine::Server::Notification::Support::RelayToSky::Fn(
						self,

						"sky://workspace/applyEdit",

						&Parameter,

						"",

						"",
					);
				},

				"window.showTextDocument" => {
					Vine::Server::Notification::Support::RelayToSky::Fn(
						self,

						"sky://window/showTextDocument",

						&Parameter,

						"",

						"",
					);
				},

				"webview.setTitle"
				| "webview.setIconPath"
				| "webview.setHtml"
				| "webview.setOptions"
				| "webview.updateView"
				| "webview.reveal" => {
					Vine::Server::Notification::WebviewLifecycle::Fn(
						self,

						&MethodName,

						&Parameter,
					)
					.await;
				},

				"window.createTerminal" => {
					Vine::Server::Notification::WindowCreateTerminal::Fn(
						self, &Parameter,
					)
					.await;
				},

				"terminal.sendText" | "terminal.show" | "terminal.hide"
				| "terminal.dispose" => {
					Vine::Server::Notification::TerminalLifecycle::Fn(
						self,

						&MethodName,

						&Parameter,
					)
					.await;
				},

				"terminal.resize" => {
					// Reuse the typed ResizeTerminal handler; it only reads
					// the shared environment.
					let Service =
						crate::RPC::CocoonService::CocoonServiceImpl::new(
							self.RunTime.Environment.clone(),
						);

					crate::RPC::CocoonService::GenericNotification::TerminalResize::Fn(
						&Service, &Parameter,
					)
					.await;
				},

				"tree.refresh" => {
					Vine::Server::Notification::Support::RelayToSky::Fn(
						self,

						"sky://tree-view/refresh",

						&Parameter,

						"grpc",

						"[Tree] refresh",
					);
				},

				"terminal.envCollection.replace"
				| "terminal.envCollection.append"
				| "terminal.envCollection.prepend"
				| "terminal.envCollection.delete"
				| "terminal.envCollection.clear"
				| "terminal.envCollection.setPersistent"
				| "terminal.envCollection.setDescription" => {
					super::Notification::TerminalEnvironmentCollection::TerminalEnvironmentCollectionDispatch(
						self,

						&MethodName,

						&Parameter,
					)
					.await;
				},

				"window.createTextEditorDecorationType"
				| "window.disposeTextEditorDecorationType" => {
					Vine::Server::Notification::DecorationTypeLifecycle::Fn(
						self,

						&MethodName,

						&Parameter,
					)
					.await;
				},

				"window.setTextEditorDecorations" => {
					Vine::Server::Notification::SetTextEditorDecorations::Fn(
						self, &Parameter,
					)
					.await;
				},

				"window.applyTextEdits" => {
					Vine::Server::Notification::ApplyTextEdits::Fn(
						self, &Parameter,
					)
					.await;
				},

				"debug.addBreakpoints"
				| "debug.removeBreakpoints"
				| "debug.consoleAppend" => {
					Vine::Server::Notification::DebugLifecycle::Fn(
						self,

						&MethodName,

						&Parameter,
					)
					.await;
				},

				"debug.dap-message" | "debug.breakpointsChanged"
				| "debug.sessionStart" | "debug.sessionEnd" | "debug.start"
				| "debug.stop" | "debug.register" => {
					Vine::Server::Notification::DebugLifecycle::Fn(
						self,

						&MethodName,

						&Parameter,
					)
					.await;
				},

				"statusBar.update" | "statusBar.dispose" => {
					Vine::Server::Notification::StatusBarLifecycle::Fn(
						self,

						&MethodName,

						&Parameter,
					)
					.await;
				},

				"statusBar.create" | "statusBar.set-entry"
				| "statusBar.dispose-entry" | "statusBar.set-message"
				| "statusBar.dispose-message" => {
					Vine::Server::Notification::StatusBarLifecycle::Fn(
						self,

						&MethodName,

						&Parameter,
					)
					.await;
				},

				"statusBar.message" => {
					Vine::Server::Notification::StatusBarMessage::Fn(
						self, &Parameter,
					)
					.await;
				},

				"window.showMessage" => {
					Vine::Server::Notification::WindowShowMessage::Fn(
						self, &Parameter,
					)
					.await;
				},

				Store::Vocabulary::Mechanism::Register_Command => {
					Vine::Server::Notification::RegisterCommand::Fn(
						self, &Parameter,
					)
					.await;
				},

				"unregisterCommand" => {
					Vine::Server::Notification::UnregisterCommand::Fn(
						self, &Parameter,
					)
					.await;
				},

				"unregister_authentication_provider" => {
					Vine::Server::Notification::Support::UnregisterByHandle::Fn(
						self,

						&Parameter,

						"authentication",
					);
				},

				"unregister_debug_adapter" => {
					Vine::Server::Notification::Support::UnregisterByHandle::Fn(
						self,

						&Parameter,

						"debug_adapter",
					);
				},

				"unregister_debug_configuration_provider" => {
					Vine::Server::Notification::Support::UnregisterByHandle::Fn(
						self,

						&Parameter,

						"debug_configuration",
					);
				},

				"unregister_external_uri_opener" => {
					Vine::Server::Notification::Support::UnregisterByHandle::Fn(
						self,

						&Parameter,

						"external_uri_opener",
					);
				},

				"unregister_remote_authority_resolver" => {
					Vine::Server::Notification::Support::UnregisterByHandle::Fn(
						self,

						&Parameter,

						"remote_authority_resolver",
					);
				},

				"unregister_task_provider" => {
					Vine::Server::Notification::Support::UnregisterByHandle::Fn(
						self, &Parameter, "task",
					);

					// Remove the real extHost task provider handle from the
					// task registry as well as the generic ProviderRegistration
					// entry handled above.
					let Handle = Parameter
						.get("handle")
						.and_then(serde_json::Value::as_u64)
						.unwrap_or(0) as u32;

					if Handle != 0 {
						self.RunTime
							.Environment
							.ApplicationState
							.Feature
							.Tasks
							.UnregisterProvider(Handle);
					}
				},

				"unregister_file_system_provider" => {
					// Remove the scheme from the shared provider registry so
					// later `fs.*`/`FileSystem.*` calls on it fail with the
					// unsupported-scheme error instead of reaching a disposed
					// provider. The legacy payload may name only the scheme,
					// so the handle from the removed entry is used to prune
					// the language-provider map too.
					let Removed =
						crate::Environment::FileSystemProvider::Registry::UnregisterFromParams(
							&Parameter,
						);

					if let Some(Registration) = &Removed {
						self.RunTime
							.Environment
							.ApplicationState
							.Extension
							.ProviderRegistration
							.UnregisterProvider(Registration.Handle as u32);
					}

					dev_log!(
						"provider-register",

						"[ProviderUnregister] file_system scheme={} removed={}",

						M!(Parameter |> Key("scheme") |> Texted |> Or("")),

						Removed.is_some()
					);

					Vine::Server::Notification::Support::UnregisterByHandle::Fn(
						self,

						&Parameter,

						"file_system",
					);
				},

				"unregister_scm_provider" => {
					Vine::Server::Notification::UnregisterSCMProvider::Fn(
						self, &Parameter,
					)
					.await;
				},

				"unregister_uri_handler" => {
					dev_log!(
						"provider-register",

						"[ProviderUnregister] uri_handler scheme={}",

						M!(Parameter |> Key("scheme") |> Texted |> Or(""))
					);

					Vine::Server::Notification::Support::UnregisterByHandle::Fn(
						self,

						&Parameter,

						"uri_handler",
					);
				},

				"update_scm_group" => {
					Vine::Server::Notification::UpdateSCMGroup::Fn(
						self, &Parameter,
					)
					.await;
				},

				"register_scm_provider" => {
					Vine::Server::Notification::RegisterSCMProvider::Fn(
						self, &Parameter,
					)
					.await;
				},

				"register_scm_resource_group" => {
					Vine::Server::Notification::RegisterSCMResourceGroup::Fn(
						self, &Parameter,
					)
					.await;
				},

				"progress.update" => {
					Vine::Server::Notification::Support::RelayToSky::Fn(
						self,

						"sky://notification/progress-update",

						&Parameter,

						"grpc",

						"[Progress] update",
					);
				},

				"progress.complete" => {
					Vine::Server::Notification::Support::RelayToSky::Fn(
						self,

						"sky://progress/complete",

						&Parameter,

						"grpc",

						"[Progress] complete",
					);
				},

				"setStatusBarText" => {
					Vine::Server::Notification::SetStatusBarText::Fn(
						self, &Parameter,
					)
					.await;
				},

				"disposeStatusBarItem" => {
					Vine::Server::Notification::DisposeStatusBarItem::Fn(
						self, &Parameter,
					)
					.await;
				},

				"tests.controller_created" => {
					Vine::Server::Notification::Support::RelayToSky::Fn(
						self,

						"sky://tests/controller-created",

						&Parameter,

						"grpc",

						"[Tests] controller created",
					);
				},

				"tests.run_started" => {
					Vine::Server::Notification::Support::RelayToSky::Fn(
						self,

						"sky://tests/run-started",

						&Parameter,

						"grpc",

						"[Tests] run started",
					);
				},

				"tests.run_ended" => {
					Vine::Server::Notification::Support::RelayToSky::Fn(
						self,

						"sky://tests/run-ended",

						&Parameter,

						"grpc",

						"[Tests] run ended",
					);
				},

				"tests.result" => {
					Vine::Server::Notification::Support::RelayToSky::Fn(
						self,

						"sky://tests/result",

						&Parameter,

						"grpc",

						"[Tests] result",
					);
				},

				"output.create" => {
					Vine::Server::Notification::Support::RelayToSky::Fn(
						self,

						"sky://output/create",

						&Parameter,

						"grpc",

						"[Output] create",
					);
				},

				"output.append" => {
					Vine::Server::Notification::Support::RelayToSky::Fn(
						self,

						"sky://output/append",

						&Parameter,

						"grpc",

						"[Output] append",
					);
				},

				"output.appendLine" => {
					Vine::Server::Notification::OutputAppendLine::Fn(
						self, &Parameter,
					)
					.await;
				},

				"output.clear" => {
					Vine::Server::Notification::Support::RelayToSky::Fn(
						self,

						"sky://output/clear",

						&Parameter,

						"grpc",

						"[Output] clear",
					);
				},

				"output.show" | "output.reveal" => {
					Vine::Server::Notification::Support::RelayToSky::Fn(
						self,

						"sky://output/show",

						&Parameter,

						"grpc",

						"[Output] show",
					);
				},

				"output.dispose" => {
					Vine::Server::Notification::Support::RelayToSky::Fn(
						self,

						"sky://output/dispose",

						&Parameter,

						"grpc",

						"[Output] dispose",
					);
				},

				"output.replace" => {
					Vine::Server::Notification::OutputReplace::Fn(
						self, &Parameter,
					)
					.await;
				},

				"output.coalesce" => {
					// Coalescence replaces the channel buffer with new content
					// (similar to replace but may batch multiple replace
					// operations)
					Vine::Server::Notification::OutputChannelReplace::Fn(
						self, &Parameter,
					)
					.await;
				},

				"outputChannel.create" => {
					Vine::Server::Notification::Support::RelayToSky::Fn(
						self,

						"sky://output/create",

						&Parameter,

						"output-verbose",

						"[OutputChannel] create",
					);
				},

				"outputChannel.append" => {
					Vine::Server::Notification::OutputChannelAppend::Fn(
						self, &Parameter,
					)
					.await;
				},

				"outputChannel.clear" => {
					Vine::Server::Notification::Support::RelayToSky::Fn(
						self,

						"sky://output/clear",

						&Parameter,

						"grpc",

						"[OutputChannel] clear",
					);
				},

				"outputChannel.replace" => {
					Vine::Server::Notification::Support::RelayToSky::Fn(
						self,

						"sky://output/replace",

						&Parameter,

						"grpc",

						"[OutputChannel] replace",
					);
				},

				"outputChannel.show" => {
					Vine::Server::Notification::Support::RelayToSky::Fn(
						self,

						"sky://output/show",

						&Parameter,

						"grpc",

						"[OutputChannel] show",
					);
				},

				"outputChannel.hide" => {
					crate::RPC::CocoonService::GenericNotification::SkyEmit::OutputHide::Fn(
						Parameter.clone(),

						self.RunTime.Environment.as_ref(),
					);
				},

				"outputChannel.dispose" => {
					Vine::Server::Notification::Support::RelayToSky::Fn(
						self,

						"sky://output/dispose",

						&Parameter,

						"grpc",

						"[OutputChannel] dispose",
					);
				},

				"webview.postMessage" => {
					Vine::Server::Notification::WebviewPostMessage::Fn(
						self, &Parameter,
					)
					.await;
				},

				"webview.dispose" => {
					Vine::Server::Notification::WebviewDispose::Fn(
						self, &Parameter,
					)
					.await;
				},

				"set_language_configuration" => {
					Vine::Server::Notification::SetLanguageConfiguration::Fn(
						self, &Parameter,
					)
					.await;
				},

				"openExternal" => {
					Vine::Server::Notification::OpenExternal::Fn(
						self, &Parameter,
					)
					.await;
				},

				"security.incident" => {
					Vine::Server::Notification::SecurityIncident::Fn(
						self, &Parameter,
					)
					.await;
				},

				"register_file_system_provider" => {
					// Record the scheme → handle entry in the shared provider
					// registry so non-`file` `fs.*`/`FileSystem.*` calls and
					// custom-scheme document opens resolve the extension host
					// provider. The language-feature map below only tracks the
					// handle and does not drive the file-system bridge.
					match crate::Environment::FileSystemProvider::Registry::RegisterFromParams(
						&Parameter,
					) {
						Ok(Registration) => {
							dev_log!(
								"provider-register",

								"[FileSystemProvider] registered scheme='{}' \
								 handle={} from legacy notification",
								Registration.Scheme,

								Registration.Handle
							);
						},

						Err(Reason) => {
							dev_log!(
								"provider-register",

								"warn: [FileSystemProvider] legacy notification \
								 registration failed: {}",
								Reason
							);
						},
					}

					// When an extension registers a file-system provider for a
					// virtual scheme, fire `onFileSystem:{scheme}` activation so
					// extensions that declare `"activationEvents":
					// ["onFileSystem:xyz"]` in their manifest are
					// activated. The provider itself is registered
					// through the same RegisterLanguageProvider path
					// as all other providers, so handle/registry state is kept.
					let Scheme = M!(Parameter |> Key("scheme") |> Texted |> Or(""));

					if !Scheme.is_empty() {
						let ActivationEvent = format!("onFileSystem:{}", Scheme);

						dev_log!(
							"provider-register",

							"[FileSystemProvider] scheme={} → firing \
							 $activateByEvent({})",
							Scheme,

							ActivationEvent
						);

						let _ = crate::Vine::Client::SendNotification::Fn(
							"cocoon-main".to_string(),

							"$activateByEvent".to_string(),

							serde_json::json!({ "activationEvent": ActivationEvent }),
						)
						.await;
					}

					// Also register the provider via the standard language-feature
					// registry so handle tracking works.
					let Recognised =
						Vine::Server::Notification::RegisterLanguageProvider::Fn(
							self,

							&MethodName,

							&Parameter,
						)
						.await;

					if !Recognised {
						dev_log!(
							"grpc",

							"warn: [register] file_system provider registered but \
							 not in language-feature map"
						);
					}
				},

				"register_authentication_provider"
				| "register_call_hierarchy_provider"
				| "register_code_actions_provider"
				| "register_code_lens_provider"
				| "register_color_provider"
				| "register_completion_item_provider"
				| "register_debug_adapter"
				| "register_debug_configuration_provider"
				| "register_declaration_provider"
				| "register_definition_provider"
				| "register_document_drop_edit_provider"
				| "register_document_formatting_provider"
				| "register_document_highlight_provider"
				| "register_document_link_provider"
				| "register_document_paste_edit_provider"
				| "register_document_range_formatting_provider"
				| "register_document_symbol_provider"
				| "register_evaluatable_expression_provider"
				| "register_external_uri_opener"
				| "register_file_decoration_provider"
				| "register_folding_range_provider"
				| "register_hover_provider"
				| "register_implementation_provider"
				| "register_inlay_hints_provider"
				| "register_inline_completion_item_provider"
				| "register_inline_completion_provider"
				| "register_inline_edit_provider"
				| "register_inline_values_provider"
				| "register_linked_editing_range_provider"
				| "register_mapped_edits_provider"
				| "register_multi_document_highlight_provider"
				| "register_notebook_content_provider"
				| "register_notebook_serializer"
				| "register_on_type_formatting_provider"
				| "register_reference_provider"
				| "register_remote_authority_resolver"
				| "register_rename_provider"
				| "register_resource_label_formatter"
				| "register_selection_range_provider"
				| "register_semantic_tokens_provider"
				| "register_signature_help_provider"
				| "register_task_provider"
				| "register_terminal_link_provider"
				| "register_terminal_profile_provider"
				| "register_text_document_content_provider"
				| "register_type_definition_provider"
				| "register_type_hierarchy_provider"
				| "register_uri_handler"
				| "register_tree_view_provider"
				| "register_document_range_semantic_tokens_provider"
				| "register_new_symbol_names_provider"
				| "register_structural_diff_provider"
				| "register_work_space_symbol_provider" => {
					let Recognised =
						Vine::Server::Notification::RegisterLanguageProvider::Fn(
							self,

							&MethodName,

							&Parameter,
						)
						.await;

					if !Recognised {
						dev_log!(
							"grpc",

							"warn: [register] unroutable provider type '{}' - \
							 returning false",
							MethodName
						);
					}
				},

				"markers.change" | "language.markers.change" => {
					let Owner = M!(Parameter |> Key("owner") |> Texted |> Or("unknown") |> Genic);

					let Entries = M!(Parameter
						|> Key("entries")
						|> Clone
						|> Or(serde_json::json!([])));

					use Common::{
						Diagnostic,
						Diagnostic::Manager::Trait as _,
					};

					let _ = self
						.RunTime
						.Environment
						.SetDiagnostics(Owner, Entries)
						.await;
				},

				"languageClient.status" | "languageServer.status" => {
					let _ = crate::Transport::RendererAdapter::Emit_On(
						&self.ApplicationHandle,

						"sky://language/server-status",

						Parameter.clone(),
					);
				},

				"extension.activating" => {
					let ExtID =
						M!(Parameter |> Key("id") |> Texted |> Or("unknown"));

					dev_log!(
						"extensions",

						"[Vine] extension.activating: {}",

						ExtID
					);
				},

				"task.completed" | "tasks.completed" => {
					let TaskID = M!(Parameter |> Key("id") |> Numbered |> Or(0));

					// Remove from active executions; the run is finished.
					self.RunTime
						.Environment
						.ApplicationState
						.Feature
						.Tasks
						.Remove(TaskID);

					let _ = crate::Transport::RendererAdapter::Emit_On(
						&self.ApplicationHandle,

						"sky://task/completed",

						Parameter.clone(),
					);
				},

				"debug.session.stopped" | "debug.stopped" => {
					let SessionID = M!(Parameter |> Key("sessionId") |> Texted |> Or("") |> Genic);

					if !SessionID.is_empty() {
						self.RunTime
							.Environment
							.ApplicationState
							.Feature
							.Debug
							.UnregisterDebugSession(&SessionID);
					}

					let _ = crate::Transport::RendererAdapter::Emit_On(
						&self.ApplicationHandle,

						"sky://debug/stopped",

						Parameter.clone(),
					);
				},
			},

			Fallback: {
				// MainContext-style methods (`$onDid*`, `$accept*`, `$update*`,
				// `$set*`, `$show*`, `$hide*`, `$dispose*`, `$register*`,
				// `$unregister*`, `$provide*`, ...) normally arrive as Relay
				// requests through `ProcessMountainRequest`, but a bridge may
				// send the same spelling fire-and-forget on this notification
				// channel. Reuse the shared Track request dispatcher for any
				// method a real domain claims (exact spelling first, then the
				// `$`-stripped Relay spelling) so those notifications reach the
				// same providers and Sky channels instead of being dropped.
				let StrippedMethod =
					MethodName.strip_prefix('$').unwrap_or(MethodName.as_str());

				let RoutableMethod = if crate::EffectClaims::Domain(
					MethodName.as_str(),
				)
				.is_some()

				{
					Some(MethodName.as_str())
				} else if crate::EffectClaims::Domain(StrippedMethod).is_some()

				{
					Some(StrippedMethod)
				} else {
					None
				};

				if let Some(Routable) = RoutableMethod {
					match Track::SideCarRequest::DispatchSideCarRequest(
						self.ApplicationHandle.clone(),

						self.RunTime.clone(),

						"cocoon-main",

						Routable.to_string(),

						Parameter.clone(),
					)
					.await
					{
						Ok(_) => {
							dev_log!(
								"grpc-verbose",

								"[MountainVinegRPCService] Notification handled \
								 by Track: '{}' as '{}'",
								MethodName,

								Routable
							);

							return Ok(Response::new(Empty {}));
						},

						Err(Error) => {
							dev_log!(
								"grpc",

								"warn: [MountainVinegRPCService] Notification \
								 Track dispatch failed for '{}': {}",
								MethodName,

								Error
							);
						},
					}
				}

				dev_log!(
					"grpc",

					"[MountainVinegRPCService] Cocoon notification: {}",

					MethodName
				);

				let PayloadPreview = if NotificationData.parameter.len() <= 160
				{
					String::from_utf8_lossy(&NotificationData.parameter)
						.into_owned()
				} else {
					let Slice = &NotificationData.parameter[..160];

					format!("{}...", String::from_utf8_lossy(Slice))
				};

				dev_log!(
					"notif-drop",

					"[NotifDrop] method={} payload_bytes={} preview={:?} \
					 (falls through to cocoon:{} event)",
					MethodName,

					NotificationData.parameter.len(),

					PayloadPreview,

					MethodName
				);

				let SanitizedMethod:String = MethodName
					.chars()
					.map(|C| {
						match C {
							'a'..='z'
							| 'A'..='Z'
							| '0'..='9'
							| '-'
							| '/'
							| ':'
							| '_' => C,
							'.' => '/',
							_ => '-',
						}
					})
					.collect();

				let EventName = format!("cocoon:{}", SanitizedMethod);

				match crate::Transport::RendererAdapter::Emit_On(
					&self.ApplicationHandle,

					&EventName,

					Parameter,
				) {
					Err(Error) => {
						dev_log!(
							"grpc",

							"warn: [MountainVinegRPCService] Failed to emit \
							 {}: {}",
							EventName,

							Error
						);
					},

					Ok(_) => {},
				}
			},
		}

		Ok(Response::new(Empty {}))
	}

	/// Cancels an in-flight operation by firing its registered token.
	async fn cancel_operation(
		&self,

		request:Request<CancelOperationRequest>,
	) -> Result<Response<Empty>, Status> {
		let cancel_request = request.into_inner();

		let RequestIdentifierToCancel =
			cancel_request.request_identifier_to_cancel;

		dev_log!(
			"grpc",
			"[MountainVinegRPCService] Received CancelOperation request for \
			 RequestID: {}",
			RequestIdentifierToCancel
		);

		match self.ActiveOperations.get_cloned(&RequestIdentifierToCancel) {
			Some(token) => {
				token.cancel();

				self.ActiveOperations.remove(&RequestIdentifierToCancel);

				dev_log!(
					"grpc",
					"[MountainVinegRPCService] Successfully initiated \
					 cancellation for operation {}",
					RequestIdentifierToCancel
				);

				Ok(Response::new(Empty {}))
			},

			None => {
				dev_log!(
					"grpc",
					"warn: [MountainVinegRPCService] Cannot cancel operation \
					 {}: operation not found (may have already completed)",
					RequestIdentifierToCancel
				);

				Ok(Response::new(Empty {}))
			},
		}
	}
}

/// Detached read pump for the Cocoon→Mountain bidirectional `Envelope`
/// stream (`open_channel_from_cocoon`). Mirrors
/// `RPC::CocoonService::SpawnChannelReadPump` for the `MountainService`
/// context: Notification → `send_cocoon_notification`; Request →
/// `process_cocoon_request` with the response pushed back via the outbound
/// sender; Response → unexpected on this direction, logged and dropped;
/// Cancel → `cancel_operation` (fires the matching `ActiveOperations`
/// token). Removes the `CHANNEL_REGISTRY` entry when the stream closes so
/// stale senders are not retained.
fn SpawnCocoonChannelReadPump(
	Service:MountainVinegRPCService,

	ChannelID:u64,

	mut Inbound:tonic::Streaming<Vine::Generated::Envelope>,

	OutTx:tokio::sync::mpsc::Sender<Vine::Generated::Envelope>,
) {
	use futures_util::StreamExt;
	use Vine::Generated::{Envelope, envelope::Payload};

	tauri::async_runtime::spawn(async move {
		while let Some(FrameResult) = Inbound.next().await {
			let Frame = M!(Take_Ok(FrameResult, F, Status, {
				dev_log!(
					"grpc",
					"[MountainVinegRPCService] channel_id={} inbound error: {}",
					ChannelID,
					Status
				);

				break;
			}));

			match M!(Take_Some_Or(Frame.payload, P, continue)) {
				Payload::Notification(N) => {
					let _ =
						Service.send_cocoon_notification(Request::new(N)).await;
				},
				Payload::Request(R) => {
					let RequestIdentifier = R.request_identifier;

					if OutTx
						.send(
							match Service
								.process_cocoon_request(Request::new(R))
								.await
							{
								Ok(gRPCResponse) => {
									Envelope {
										channel_id:ChannelID,
										payload:Some(Payload::Response(
											gRPCResponse.into_inner(),
										)),
									}
								},
								Err(Status) => {
									Envelope {
										channel_id:ChannelID,
										payload:Some(Payload::Response(
											GenericResponse {
												error:Some(RPCError {
													code:Status.code() as i32,
													data:Vec::new(),
													message:Status
														.message()
														.to_string(),
												}),
												request_identifier:
													RequestIdentifier,
												result:Vec::new(),
											},
										)),
									}
								},
							},
						)
						.await
						.is_err()
					{
						break;
					}
				},
				Payload::Response(_) => {
					dev_log!(
						"grpc",
						"[MountainVinegRPCService] channel_id={} unexpected \
						 Response frame; ignored",
						ChannelID
					);
				},
				Payload::Cancel(C) => {
					let _ = Service.cancel_operation(Request::new(C)).await;
				},
			}
		}

		crate::RPC::CocoonService::CHANNEL_REGISTRY.remove(&ChannelID);

		dev_log!(
			"grpc",
			"[MountainVinegRPCService] open_channel_from_cocoon channel_id={} \
			 closed",
			ChannelID
		);
	});
}
