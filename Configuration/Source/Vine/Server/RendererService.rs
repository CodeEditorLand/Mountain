//! # LibraryMountain::Vine::Server::RendererService: generic renderer gRPC surface
//!
//! ## Contract
//!
//! - `RendererService` implements the
//!   `Vine::Generated::renderer_service_server:: RendererService` trait:
//!   `call`, `notify`, `cancel`, `open_stream` and `watch`, reusing the generic
//!   `GenericRequest` / `GenericResponse` / `GenericNotification` /
//!   `CancelOperationRequest` / `Envelope` messages.
//! - `Create(<AppHandle>) -> Self` builds the service around one
//!   `GrpcRendererTransport` (dispatch handle plus emitter) and one
//!   per-connection registry keyed by `ChannelId`: connection `0` is the unary
//!   connection used by `call` / `notify` / `cancel`; `open_stream` and `watch`
//!   each allocate a fresh `ChannelId` with its own `ActiveOperations` map,
//!   outbound `Envelope` sender and (for `watch`) channel filter. There is no
//!   second active-operation map and no second channel registry.
//! - `call` and every `Request` frame on `open_stream` run through the single
//!   `Transport::RendererAdapter::dispatch_renderer_method` seam; `notify` and
//!   `Notification` frames run through the same seam as fire-and-forget
//!   requests. `open_stream` answers with `Envelope` `Response` frames carrying
//!   the request id and the connection `ChannelId`.
//! - `watch` opens a server-streaming event subscription: the notification
//!   `Method` is the channel filter (empty or `*` matches every channel,
//!   `prefix*` is a prefix match, anything else is an exact match) and matching
//!   Mountain emits arrive as `Envelope` `Notification` frames.
//! - Mountain emits reach attached streams through `RendererAdapter::emit`: the
//!   first attached stream attaches the service's emitter to the shared
//!   `GrpcRendererTransport` and installs it in the renderer port; the last
//!   detached stream detaches it and restores `TauriRendererTransport`. While
//!   no stream is attached `GrpcRendererTransport::Emit` refuses, so the Tauri
//!   emit path is unchanged.
//! - `MUST` validate each request before dispatch: non-empty method name of at
//!   most 128 bytes and a parameter payload of at most 4 MB.
//! - `MUST` register every dispatched request in its connection's
//!   `ActiveOperations` and unregister it on completion, cancellation and error
//!   paths; `cancel` and an `open_stream` `Cancel` frame fire the matching
//!   connection token.
//! - `MUST` map validation, parse, cancellation, dispatch and serialization
//!   failures to JSON-RPC error responses (`-32602` invalid params, `-32700`
//!   parse, `-32800` cancelled, `-32000` server failure, `-32603` result
//!   serialization failure) on `GenericResponse.error`.
//!
//! ## Limits
//!
//! - Unary `call` / `notify` / `cancel` carry no transport connection identity,
//!   so they share connection `0`; a `cancel` RPC reaches only connection `0`
//!   (cancel an `open_stream` request with the stream's `Cancel` frame).
//! - A request frame on `open_stream` is dispatched sequentially by the read
//!   pump; concurrent renderer requests use the unary `call` RPC or separate
//!   streams.
//! - A slow or full stream drops the frame (`try_send`) instead of applying
//!   backpressure; the emit returns an error when no stream accepts it.
//! - The renderer port is process-wide (`RendererAdapter::Install`); while a
//!   renderer stream is attached every `Emit_On` site routes to it, and the
//!   transport restored on the last detach is the Tauri transport.
//! - Does not authenticate callers itself: the shared tonic router in
//!   `Initialize` wraps it in the `SessionInterceptor` and the 4 MB message
//!   caps.
//! - Does not forward a correlation id to the Tauri cancellation registry;
//!   cancellation is the connection token racing the dispatch future (the
//!   dispatch future is dropped on cancel, so cooperative cancel verbs are not
//!   invoked).
//! - `Watch` ignores the notification `Parameter` (it is size-checked only);
//!   the filter is the notification `Method`.
//! - `Initialize` mounts it behind `RouteCocoon` on the same router as
//!   `MountainService` and `CocoonService`; the `VineGRPC`/`VineGRPCWeb` routes
//!   select the renderer gRPC client that calls it.

use std::{
	collections::HashMap,
	pin::Pin,
	sync::{
		Arc,
		atomic::{AtomicU64, AtomicUsize, Ordering},
	},
	task::{Context, Poll},
};

use bbtree::BBTreeMap;
use futures_util::Stream;
use parking_lot::{Mutex, RwLock};
use serde_json::{Value, json};
use tauri::AppHandle;
use tonic::{Request, Response, Status};
use Vine::Generated::{
	CancelOperationRequest,
	Empty,
	Envelope,
	GenericNotification,
	GenericRequest,
	GenericResponse,
	RpcError as RPCError,
	envelope::Payload as EnvelopePayload,
	renderer_service_server::RendererService as RendererServiceTrait,
};

use crate::{
	Transport::RendererAdapter::{
		GrpcEmitter,
		GrpcRendererTransport,
		Install,
		RendererTransport,
		TauriRendererTransport,
		dispatch_renderer_method,
	},
	dev_log,
};

/// Configuration for the renderer gRPC surface.
mod ServiceConfig {
	/// Maximum method name length, matching `MountainService`.
	pub const MaxMethodNameLength:usize = 128;

	/// Maximum parameter payload size (4 MB), matching `MountainService`.
	pub const MaxParameterBytes:usize = 4 * 1024 * 1024;

	/// Outbound frames buffered per `open_stream` connection.
	pub const StreamBuffer:usize = 1024;

	/// Outbound frames buffered per `watch` subscription.
	pub const WatchBuffer:usize = 256;
}

/// One renderer connection: its channel id, cancellation table and outbound
/// frame sink. Connection `0` has no sink (unary calls).
struct RendererConnection {
	/// Registry-assigned channel id, carried on every outbound `Envelope`.
	ChannelID:u64,

	/// In-flight requests of this connection, keyed by the wire
	/// `RequestIdentifier`; cancelled on `Cancel`, stream close and
	/// `cancel_operation`.
	ActiveOperations:Arc<BBTreeMap<u64, tokio_util::sync::CancellationToken>>,

	/// Outbound `Envelope` sender for an attached stream (`open_stream` or
	/// `watch`); `None` for the unary connection.
	Outbound:Option<tokio::sync::mpsc::Sender<Envelope>>,

	/// Event channel filter for a `watch` connection; `None` for
	/// `open_stream` and unary traffic.
	WatchFilter:Option<String>,
}

/// Generic renderer gRPC service mounted on Mountain's Vine server.
#[derive(Clone)]
pub struct RendererService {
	/// Host handle used for the shared dispatch path and Tauri fallback.
	ApplicationHandle:AppHandle,

	/// Shared gRPC renderer transport: dispatch handle and attachable emitter.
	Transport:Arc<GrpcRendererTransport>,

	/// Per-connection state keyed by `ChannelId`; `0` is always the unary
	/// connection.
	Connections:Arc<RwLock<HashMap<u64, Arc<RendererConnection>>>>,

	/// Next stream channel id; `0` is reserved for the unary connection.
	NextChannelID:Arc<AtomicU64>,

	/// Number of attached streams (`open_stream` plus `watch`) that hold the
	/// renderer transport installed in the emit port.
	Streams:Arc<AtomicUsize>,

	/// Serializes attach/detach so the emit port never ends with the Tauri
	/// transport while a stream is still attached.
	TransportLock:Arc<Mutex<()>>,
}

impl RendererService {
	/// Builds the service with the unary connection registered.
	pub fn Create(ApplicationHandle:AppHandle) -> Self {
		let Transport =
			Arc::new(GrpcRendererTransport::New(ApplicationHandle.clone()));

		let Unary = Arc::new(RendererConnection {
			ChannelID:0,

			ActiveOperations:Arc::new(BBTreeMap::new()),

			Outbound:None,

			WatchFilter:None,
		});

		let mut Connections = HashMap::new();

		Connections.insert(0, Unary);

		Self {
			ApplicationHandle,

			Transport,

			Connections:Arc::new(RwLock::new(Connections)),

			NextChannelID:Arc::new(AtomicU64::new(1)),

			Streams:Arc::new(AtomicUsize::new(0)),

			TransportLock:Arc::new(Mutex::new(())),
		}
	}

	/// Returns the connection registered under `ChannelID`.
	fn Connection(&self, ChannelID:u64) -> Option<Arc<RendererConnection>> {
		self.Connections.read().get(&ChannelID).cloned()
	}

	/// Registers one in-flight operation on `Connection` and returns its
	/// cancellation token.
	fn Register_Operation(
		Connection:&RendererConnection,

		RequestID:u64,
	) -> tokio_util::sync::CancellationToken {
		let Token = tokio_util::sync::CancellationToken::new();

		let _ = Connection.ActiveOperations.insert(RequestID, Token.clone());

		Token
	}

	/// Removes one in-flight operation from `Connection`.
	fn Unregister_Operation(Connection:&RendererConnection, RequestID:u64) {
		Connection.ActiveOperations.remove(&RequestID);
	}

	/// Runs one validated request through the shared renderer dispatch seam
	/// and maps its outcome to a `GenericResponse`.
	async fn Dispatch_Request(
		&self,

		Connection:&Arc<RendererConnection>,

		RequestData:GenericRequest,
	) -> GenericResponse {
		let RequestIdentifier = RequestData.request_identifier;

		let MethodName = RequestData.method.clone();

		if let Err(Message) = Validate_Method(&MethodName) {
			dev_log!(
				"grpc",
				"warn: [RendererService] Request [ID: {}] validation failed: {}",
				RequestIdentifier,
				Message
			);

			let ErrorData = serde_json::to_vec(
				&json!({ "detail": &Message, "method": &MethodName }),
			)
			.ok();

			return Error_Response(
				RequestIdentifier,
				-32602,
				Message,
				ErrorData,
			);
		}

		if let Err(Message) = Validate_Parameter(&RequestData.parameter) {
			dev_log!(
				"grpc",
				"warn: [RendererService] Request [ID: {}] validation failed: {}",
				RequestIdentifier,
				Message
			);

			let ErrorData = serde_json::to_vec(
				&json!({ "detail": &Message, "method": &MethodName }),
			)
			.ok();

			return Error_Response(
				RequestIdentifier,
				-32602,
				Message,
				ErrorData,
			);
		}

		let ParametersValue = match Parse_Parameters(&RequestData.parameter) {
			Ok(Parsed) => Parsed,

			Err(Message) => {
				dev_log!(
					"grpc",
					"error: [RendererService] Failed to deserialize parameters \
					 for method '{}': {}",
					MethodName,
					Message
				);

				let ErrorData = serde_json::to_vec(
					&json!({ "detail": &Message, "method": &MethodName }),
				)
				.ok();

				return Error_Response(
					RequestIdentifier,
					-32700,
					format!(
						"Failed to deserialize parameters for method '{}': {}",
						MethodName, Message
					),
					ErrorData,
				);
			},
		};

		let Token = Self::Register_Operation(Connection, RequestIdentifier);

		let Transport:&dyn RendererTransport = self.Transport.as_ref();

		let DispatchFuture = dispatch_renderer_method(
			Transport,
			MethodName.clone(),
			ParametersValue,
			None,
		);

		let DispatchResult = tokio::select! {
			_ = Token.cancelled() => {
				Self::Unregister_Operation(Connection, RequestIdentifier);

				dev_log!(
					"grpc",

					"[RendererService] Request [ID: {}] '{}' cancelled before \
					 completion",
					RequestIdentifier,

					MethodName
				);

				let ErrorData = serde_json::to_vec(
					&json!({ "detail": "cancelled via Cancel", "method": &MethodName }),
				)
				.ok();

				return Error_Response(
					RequestIdentifier,

					-32800,

					format!("Request '{}' cancelled", MethodName),

					ErrorData,
				);
			},

			Result_ = DispatchFuture => Result_,
		};

		Self::Unregister_Operation(Connection, RequestIdentifier);

		match DispatchResult {
			Ok(SuccessfulResult) => {
				Success_Response(RequestIdentifier, &SuccessfulResult)
			},

			Err(ErrorString) => {
				dev_log!(
					"grpc",
					"error: [RendererService] Request [ID: {}] failed: {}",
					RequestIdentifier,
					ErrorString
				);

				let ErrorData = serde_json::to_vec(
					&json!({ "detail": &ErrorString, "method": &MethodName }),
				)
				.ok();

				Error_Response(
					RequestIdentifier,
					-32000,
					ErrorString,
					ErrorData,
				)
			},
		}
	}

	/// Runs one validated notification through the shared renderer dispatch
	/// seam as a fire-and-forget request.
	async fn Dispatch_Notification(&self, Notification:GenericNotification) {
		let MethodName = Notification.method;

		let ParametersValue = match Parse_Parameters(&Notification.parameter) {
			Ok(Parsed) => Parsed,

			Err(Message) => {
				dev_log!(
					"grpc",
					"error: [RendererService] Failed to deserialize parameters \
					 for notification '{}': {}",
					MethodName,
					Message
				);

				return;
			},
		};

		let Transport:&dyn RendererTransport = self.Transport.as_ref();

		if let Err(ErrorString) = dispatch_renderer_method(
			Transport,
			MethodName.clone(),
			ParametersValue,
			None,
		)
		.await
		{
			dev_log!(
				"grpc",
				"warn: [RendererService] Notification '{}' failed: {}",
				MethodName,
				ErrorString
			);
		}
	}

	/// Installs the renderer transport in the emit port when the first stream
	/// attaches and wires its emitter to this service's connection table.
	fn Attach_Transport(&self) {
		let _Guard = self.TransportLock.lock();

		if self.Streams.fetch_add(1, Ordering::AcqRel) != 0 {
			return;
		}

		let Connections = self.Connections.clone();

		let Emitter:GrpcEmitter =
			Arc::new(move |Channel:&str, Payload:Value| {
				Broadcast_To_Streams(&Connections, Channel, Payload)
			});

		self.Transport.Attach(Emitter);

		let Installed:Arc<dyn RendererTransport> = self.Transport.clone();

		Install(Installed);

		dev_log!(
			"grpc",
			"[RendererService] renderer stream attached; renderer transport \
			 installed"
		);
	}

	/// Detaches the emitter and restores the Tauri transport when the last
	/// stream closes.
	fn Detach_Transport(&self) {
		let _Guard = self.TransportLock.lock();

		if self.Streams.fetch_sub(1, Ordering::AcqRel) != 1 {
			return;
		}

		self.Transport.Detach();

		let Tauri:Arc<dyn RendererTransport> = Arc::new(
			TauriRendererTransport::New(self.ApplicationHandle.clone()),
		);

		Install(Tauri);

		dev_log!(
			"grpc",
			"[RendererService] last renderer stream closed; Tauri transport \
			 restored"
		);
	}

	/// Removes one stream connection, cancels its in-flight operations and
	/// releases the renderer transport when no stream remains. Idempotent:
	/// the read pump and the outbound stream guard both call it.
	fn Close_Connection(&self, ChannelID:u64) {
		if ChannelID == 0 {
			return;
		}

		let Removed = self.Connections.write().remove(&ChannelID);

		let Some(Connection) = Removed else {
			return;
		};

		let _ =
			Connection.ActiveOperations.scan::<u64, ()>(.., |_Key, Token| {
				Token.cancel();

				std::ops::ControlFlow::Continue(())
			});

		self.Detach_Transport();

		dev_log!("grpc", "[RendererService] channel_id={} closed", ChannelID);
	}
}

/// Validates a method name: non-empty and at most
/// `ServiceConfig::MaxMethodNameLength` bytes.
fn Validate_Method(Method:&str) -> Result<(), String> {
	if Method.is_empty() {
		return Err("Method name cannot be empty".to_string());
	}

	if Method.len() > ServiceConfig::MaxMethodNameLength {
		return Err(format!(
			"Method name exceeds maximum length of {} characters",
			ServiceConfig::MaxMethodNameLength
		));
	}

	Ok(())
}

/// Validates a parameter payload: at most `ServiceConfig::MaxParameterBytes`.
fn Validate_Parameter(Parameter:&[u8]) -> Result<(), String> {
	if Parameter.len() > ServiceConfig::MaxParameterBytes {
		return Err("Request parameter size exceeds limit".to_string());
	}

	Ok(())
}

/// Parses a parameter payload with the same empty/null/object fast paths as
/// `MountainService`: `""` and `"null"` are `Value::Null`, `"{}"` is an empty
/// object, everything else is JSON.
fn Parse_Parameters(Parameter:&[u8]) -> Result<Value, String> {
	match Parameter {
		b"" | b"null" => Ok(Value::Null),

		b"{}" => Ok(Value::Object(serde_json::Map::new())),

		_ => {
			serde_json::from_slice(Parameter).map_err(|Error| Error.to_string())
		},
	}
}

/// Whether a `watch` channel filter matches `Channel`.
fn Filter_Matches(Filter:&str, Channel:&str) -> bool {
	if Filter.is_empty() || Filter == "*" {
		return true;
	}

	if let Some(Prefix) = Filter.strip_suffix('*') {
		return Channel.starts_with(Prefix);
	}

	Filter == Channel
}

/// Builds a JSON-RPC error response.
fn Error_Response(
	RequestIdentifier:u64,

	Code:i32,

	Message:String,

	Data:Option<Vec<u8>>,
) -> GenericResponse {
	GenericResponse {
		error:Some(RPCError {
			code:Code,
			data:Data.unwrap_or_default(),
			message:Message,
		}),

		request_identifier:RequestIdentifier,

		result:Vec::new(),
	}
}

/// Builds a successful response; a result that cannot be serialized becomes a
/// `-32603` error response instead of a panic.
fn Success_Response(RequestIdentifier:u64, Result:&Value) -> GenericResponse {
	match serde_json::to_vec(Result) {
		Ok(Result_Bytes) => {
			GenericResponse {
				error:None,

				request_identifier:RequestIdentifier,

				result:Result_Bytes,
			}
		},

		Err(Error) => {
			dev_log!(
				"grpc",
				"error: [RendererService] Failed to serialize result: {}",
				Error
			);

			Error_Response(
				RequestIdentifier,
				-32603,
				"Failed to serialize response".to_string(),
				None,
			)
		},
	}
}

/// Fans one Mountain emit to every attached renderer stream as an `Envelope`
/// `Notification` frame.
///
/// # Errors
///
/// Returns an error when no attached stream is eligible for `Channel` or when
/// none of the eligible streams accepts the frame.
fn Broadcast_To_Streams(
	Connections:&Arc<RwLock<HashMap<u64, Arc<RendererConnection>>>>,

	Channel:&str,

	Payload:Value,
) -> Result<(), String> {
	let Parameter =
		serde_json::to_vec(&Payload).map_err(|Error| Error.to_string())?;

	let Guard = Connections.read();

	let mut Eligible = 0usize;

	let mut Delivered = 0usize;

	let mut LastError:Option<String> = None;

	for (ChannelID, Connection) in Guard.iter() {
		let Some(Outbound) = &Connection.Outbound else {
			continue;
		};

		if let Some(Filter) = &Connection.WatchFilter {
			if !Filter_Matches(Filter, Channel) {
				continue;
			}
		}

		Eligible += 1;

		let Frame = Envelope {
			channel_id:*ChannelID,

			payload:Some(EnvelopePayload::Notification(GenericNotification {
				method:Channel.to_string(),

				parameter:Parameter.clone(),
			})),
		};

		match Outbound.try_send(Frame) {
			Ok(()) => Delivered += 1,

			Err(Error) => {
				LastError = Some(Error.to_string());
			},
		}
	}

	if Eligible == 0 {
		return Err(format!(
			"GrpcRendererTransport: no renderer stream attached; cannot emit \
			 '{}'",
			Channel
		));
	}

	if Delivered == 0 {
		return Err(format!(
			"GrpcRendererTransport: renderer stream is not accepting frames \
			 for '{}': {}",
			Channel,
			LastError.unwrap_or_else(|| "no receiver".to_string())
		));
	}

	Ok(())
}

/// Outbound stream for one connection; removes the connection when the client
/// drops the stream.
struct ConnectionStream {
	/// Frames pushed by the service.
	Inner:tokio_stream::wrappers::ReceiverStream<Envelope>,

	/// Owning service for connection cleanup.
	Service:RendererService,

	/// Channel id of the connection to remove on drop.
	ChannelID:u64,
}

impl Stream for ConnectionStream {
	type Item = Result<Envelope, Status>;

	fn poll_next(
		mut self: Pin<&mut Self>,

		Context_:&mut Context<'_>,
	) -> Poll<Option<Self::Item>> {
		Pin::new(&mut self.Inner).poll_next(Context_).map(|Item| Item.map(Ok))
	}
}

impl Drop for ConnectionStream {
	fn drop(&mut self) { self.Service.Close_Connection(self.ChannelID); }
}

/// Detached read pump for one `open_stream` connection: `Notification` and
/// `Request` frames go through the shared dispatch seam, `Cancel` fires the
/// connection token, `Response` is ignored (Mountain initiates no requests on
/// this stream), and the connection is closed when the stream ends.
fn Spawn_Renderer_Read_Pump(
	Service:RendererService,

	Connection:Arc<RendererConnection>,

	mut Inbound:tonic::Streaming<Envelope>,
) {
	use futures_util::StreamExt;

	let ChannelID = Connection.ChannelID;

	tauri::async_runtime::spawn(async move {
		while let Some(FrameResult) = Inbound.next().await {
			let Frame = match FrameResult {
				Ok(Frame) => Frame,

				Err(Status) => {
					dev_log!(
						"grpc",
						"[RendererService] channel_id={} inbound error: {}",
						ChannelID,
						Status
					);

					break;
				},
			};

			let Some(Payload) = Frame.payload else {
				continue;
			};

			match Payload {
				EnvelopePayload::Notification(Notification) => {
					Service.Dispatch_Notification(Notification).await;
				},

				EnvelopePayload::Request(RequestData) => {
					let Response_ = Service
						.Dispatch_Request(&Connection, RequestData)
						.await;

					let Response_Frame = Envelope {
						channel_id:ChannelID,

						payload:Some(EnvelopePayload::Response(Response_)),
					};

					let Some(Outbound) = &Connection.Outbound else {
						break;
					};

					if Outbound.send(Response_Frame).await.is_err() {
						break;
					}
				},

				EnvelopePayload::Response(_) => {
					dev_log!(
						"grpc",
						"[RendererService] channel_id={} unexpected Response \
						 frame; ignored",
						ChannelID
					);
				},

				EnvelopePayload::Cancel(Cancel) => {
					let RequestID = Cancel.request_identifier_to_cancel;

					match Connection.ActiveOperations.get_cloned(&RequestID) {
						Some(Token) => {
							Token.cancel();

							Connection.ActiveOperations.remove(&RequestID);

							dev_log!(
								"grpc",
								"[RendererService] channel_id={} cancelled \
								 operation {}",
								ChannelID,
								RequestID
							);
						},

						None => {
							dev_log!(
								"grpc",
								"warn: [RendererService] channel_id={} cannot \
								 cancel operation {}: not found",
								ChannelID,
								RequestID
							);
						},
					}
				},
			}
		}

		Service.Close_Connection(ChannelID);
	});
}

#[tonic::async_trait]
impl RendererServiceTrait for RendererService {
	type OpenStreamStream =
		Pin<Box<dyn Stream<Item = Result<Envelope, Status>> + Send + 'static>>;

	type WatchStream =
		Pin<Box<dyn Stream<Item = Result<Envelope, Status>> + Send + 'static>>;

	/// Generic request-response call from the renderer, dispatched through the
	/// shared renderer dispatch seam.
	async fn call(
		&self,

		request:Request<GenericRequest>,
	) -> Result<Response<GenericResponse>, Status> {
		let RequestData = request.into_inner();

		let Connection = self.Connection(0).ok_or_else(|| {
			Status::internal("Renderer unary connection is not registered")
		})?;

		Ok(Response::new(self.Dispatch_Request(&Connection, RequestData).await))
	}

	/// Generic fire-and-forget notification from the renderer.
	async fn notify(
		&self,

		request:Request<GenericNotification>,
	) -> Result<Response<Empty>, Status> {
		let Notification = request.into_inner();

		Validate_Method(&Notification.method)
			.map_err(|Message| Status::invalid_argument(Message))?;

		Validate_Parameter(&Notification.parameter)
			.map_err(|Message| Status::resource_exhausted(Message))?;

		self.Dispatch_Notification(Notification).await;

		Ok(Response::new(Empty {}))
	}

	/// Cancels an in-flight unary request by firing its connection token.
	async fn cancel(
		&self,

		request:Request<CancelOperationRequest>,
	) -> Result<Response<Empty>, Status> {
		let RequestID = request.into_inner().request_identifier_to_cancel;

		let Connection = self.Connection(0).ok_or_else(|| {
			Status::internal("Renderer unary connection is not registered")
		})?;

		match Connection.ActiveOperations.get_cloned(&RequestID) {
			Some(Token) => {
				Token.cancel();

				Connection.ActiveOperations.remove(&RequestID);

				dev_log!(
					"grpc",
					"[RendererService] Cancelled operation {}",
					RequestID
				);
			},

			None => {
				dev_log!(
					"grpc",
					"warn: [RendererService] Cannot cancel operation {}: not \
					 found (may have already completed)",
					RequestID
				);
			},
		}

		Ok(Response::new(Empty {}))
	}

	/// Opens a bidirectional renderer stream multiplexing `Envelope` frames.
	async fn open_stream(
		&self,

		request:Request<tonic::Streaming<Envelope>>,
	) -> Result<Response<Self::OpenStreamStream>, Status> {
		let ChannelID = self.NextChannelID.fetch_add(1, Ordering::Relaxed);

		let (OutTx, OutRx) =
			tokio::sync::mpsc::channel::<Envelope>(ServiceConfig::StreamBuffer);

		let Connection = Arc::new(RendererConnection {
			ChannelID,

			ActiveOperations:Arc::new(BBTreeMap::new()),

			Outbound:Some(OutTx),

			WatchFilter:None,
		});

		self.Connections.write().insert(ChannelID, Connection.clone());

		self.Attach_Transport();

		dev_log!(
			"grpc",
			"[RendererService] open_stream channel_id={}",
			ChannelID
		);

		Spawn_Renderer_Read_Pump(
			self.clone(),
			Connection,
			request.into_inner(),
		);

		Ok(Response::new(Box::pin(ConnectionStream {
			Inner:tokio_stream::wrappers::ReceiverStream::new(OutRx),

			Service:self.clone(),

			ChannelID,
		})))
	}

	/// Opens a server-streaming event subscription filtered by the
	/// notification `Method`.
	async fn watch(
		&self,

		request:Request<GenericNotification>,
	) -> Result<Response<Self::WatchStream>, Status> {
		let Notification = request.into_inner();

		if Notification.method.len() > ServiceConfig::MaxMethodNameLength {
			return Err(Status::invalid_argument(format!(
				"Method name exceeds maximum length of {} characters",
				ServiceConfig::MaxMethodNameLength
			)));
		}

		if Notification.parameter.len() > ServiceConfig::MaxParameterBytes {
			return Err(Status::resource_exhausted(
				"Request parameter size exceeds limit",
			));
		}

		let Filter = if Notification.method.is_empty() {
			"*".to_string()
		} else {
			Notification.method
		};

		let ChannelID = self.NextChannelID.fetch_add(1, Ordering::Relaxed);

		let (OutTx, OutRx) =
			tokio::sync::mpsc::channel::<Envelope>(ServiceConfig::WatchBuffer);

		let Connection = Arc::new(RendererConnection {
			ChannelID,

			ActiveOperations:Arc::new(BBTreeMap::new()),

			Outbound:Some(OutTx),

			WatchFilter:Some(Filter.clone()),
		});

		self.Connections.write().insert(ChannelID, Connection);

		self.Attach_Transport();

		dev_log!(
			"grpc",
			"[RendererService] watch channel_id={} filter={}",
			ChannelID,
			Filter
		);

		Ok(Response::new(Box::pin(ConnectionStream {
			Inner:tokio_stream::wrappers::ReceiverStream::new(OutRx),

			Service:self.clone(),

			ChannelID,
		})))
	}
}

#[cfg(test)]
mod Tests {
	use super::*;

	#[test]
	fn Method_Validation_Rejects_Empty_And_Overlong() {
		assert!(Validate_Method("file:stat").is_ok());

		assert!(Validate_Method("").is_err());

		assert!(
			Validate_Method(&"x".repeat(ServiceConfig::MaxMethodNameLength))
				.is_ok()
		);

		assert!(
			Validate_Method(
				&"x".repeat(ServiceConfig::MaxMethodNameLength + 1)
			)
			.is_err()
		);
	}

	#[test]
	fn Parameter_Validation_Rejects_Over_Four_Megabytes() {
		assert!(
			Validate_Parameter(&vec![0u8; ServiceConfig::MaxParameterBytes])
				.is_ok()
		);

		assert!(
			Validate_Parameter(&vec![
				0u8;
				ServiceConfig::MaxParameterBytes + 1
			])
			.is_err()
		);
	}

	#[test]
	fn Parameters_Parse_Empty_Null_Object_And_Json() {
		assert_eq!(Parse_Parameters(b"").expect("empty"), Value::Null);

		assert_eq!(Parse_Parameters(b"null").expect("null"), Value::Null);

		assert_eq!(Parse_Parameters(b"{}").expect("object"), json!({}));

		assert_eq!(Parse_Parameters(b"[1,2]").expect("array"), json!([1, 2]));

		assert!(Parse_Parameters(b"{").is_err());
	}

	#[test]
	fn Watch_Filters_Match_Exact_Wildcard_And_Prefix() {
		assert!(Filter_Matches("", "sky://output/append"));

		assert!(Filter_Matches("*", "sky://output/append"));

		assert!(Filter_Matches("sky://output/append", "sky://output/append"));

		assert!(Filter_Matches("sky://output/*", "sky://output/append"));

		assert!(Filter_Matches("sky://*", "sky://output/append"));

		assert!(!Filter_Matches("sky://editor/*", "sky://output/append"));

		assert!(!Filter_Matches("sky://output", "sky://output/append"));
	}

	#[test]
	fn Error_Responses_Carry_The_JsonRpc_Code() {
		let Response_ = Error_Response(7, -32602, "bad".to_string(), None);

		assert_eq!(Response_.request_identifier, 7);

		assert_eq!(Response_.error.expect("error").code, -32602);

		assert!(Response_.result.is_empty());
	}
}
