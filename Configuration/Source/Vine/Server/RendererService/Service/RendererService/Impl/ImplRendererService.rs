//! # LibraryMountain::Vine::Server::RendererService::Service::RendererService::Impl::ImplRendererService: gRPC trait
//!
//! ## Contract
//!
//! - Implements the generated `renderer_service_server::RendererService` trait:
//!   `call`, `notify`, `cancel`, `open_stream` and `watch`.
//! - `call` and every `Request` frame on `open_stream` run through
//!   `Dispatch_Request`; `notify` runs through `Dispatch_Notification`.
//! - `open_stream` allocates a fresh `ChannelID` with its own
//!   `ActiveOperations` map and outbound sender; `watch` adds a channel filter.
//! - `MUST` validate each request before dispatch (`ValidateMethod::Fn` /
//!   `ValidateParameter::Fn`) and keep the 4 MB parameter limit.
//!
//! ## Limits
//!
//! - Unary `call` / `notify` / `cancel` share connection `0`.
//! - Does not authenticate callers itself; `Initialize` wraps the router in
//!   `SessionInterceptor`.

#[tonic::async_trait]
impl RendererServiceTrait for ServiceRendererService {
	type OpenStreamStream =
		Pin<Box<dyn Stream<Item = Result<Envelope, Status>> + Send + 'static>>;

	type WatchStream =
		Pin<Box<dyn Stream<Item = Result<Envelope, Status>> + Send + 'static>>;

	/// Generic request-response call from the renderer, dispatched through the
	/// shared renderer dispatch seam.
	async fn call(
		&self,

		request: Request<GenericRequest>,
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

		request: Request<GenericNotification>,
	) -> Result<Response<Empty>, Status> {
		let Notification = request.into_inner();

		ValidateMethod::Fn(&Notification.method)
			.map_err(|Message| Status::invalid_argument(Message))?;

		ValidateParameter::Fn(&Notification.parameter)
			.map_err(|Message| Status::resource_exhausted(Message))?;

		self.Dispatch_Notification(Notification).await;

		Ok(Response::new(Empty {}))
	}

	/// Cancels an in-flight unary request by firing its connection token.
	async fn cancel(
		&self,

		request: Request<CancelOperationRequest>,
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

		request: Request<tonic::Streaming<Envelope>>,
	) -> Result<Response<Self::OpenStreamStream>, Status> {
		let ChannelID = self.NextChannelID.fetch_add(1, Ordering::Relaxed);

		let (OutTx, OutRx) = tokio::sync::mpsc::channel::<Envelope>(
			ServiceConfig::StreamBuffer::Const,
		);

		let Connection =
			Arc::new(RendererConnection::ContractRendererConnection {
				ChannelID,

				ActiveOperations: Arc::new(BBTreeMap::new()),

				Outbound: Some(OutTx),

				WatchFilter: None,
			});

		self.Connections.write().insert(ChannelID, Connection.clone());

		self.Attach_Transport();

		dev_log!(
			"grpc",
			"[RendererService] open_stream channel_id={}",
			ChannelID
		);

		SpawnRendererReadPump::Fn(
			self.clone(),
			Connection,
			request.into_inner(),
		);

		Ok(Response::new(Box::pin(
			ConnectionStream::ContractConnectionStream {
				Inner: tokio_stream::wrappers::ReceiverStream::new(OutRx),

				Service: self.clone(),

				ChannelID,
			},
		)))
	}

	/// Opens a server-streaming event subscription filtered by the
	/// notification `Method`.
	async fn watch(
		&self,

		request: Request<GenericNotification>,
	) -> Result<Response<Self::WatchStream>, Status> {
		let Notification = request.into_inner();

		if Notification.method.len() > ServiceConfig::MaxMethodNameLength::Const
		{
			return Err(Status::invalid_argument(format!(
				"Method name exceeds maximum length of {} characters",
				ServiceConfig::MaxMethodNameLength::Const
			)));
		}

		if Notification.parameter.len()
			> ServiceConfig::MaxParameterBytes::Const
		{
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

		let (OutTx, OutRx) = tokio::sync::mpsc::channel::<Envelope>(
			ServiceConfig::WatchBuffer::Const,
		);

		let Connection =
			Arc::new(RendererConnection::ContractRendererConnection {
				ChannelID,

				ActiveOperations: Arc::new(BBTreeMap::new()),

				Outbound: Some(OutTx),

				WatchFilter: Some(Filter.clone()),
			});

		self.Connections.write().insert(ChannelID, Connection);

		self.Attach_Transport();

		dev_log!(
			"grpc",
			"[RendererService] watch channel_id={} filter={}",
			ChannelID,
			Filter
		);

		Ok(Response::new(Box::pin(
			ConnectionStream::ContractConnectionStream {
				Inner: tokio_stream::wrappers::ReceiverStream::new(OutRx),

				Service: self.clone(),

				ChannelID,
			},
		)))
	}
}

use std::{
	pin::Pin,
	sync::{Arc, atomic::Ordering},
};

use futures_util::Stream;
use tonic::{Request, Response, Status};
use Vine::Generated::{
	CancelOperationRequest,
	Empty,
	Envelope,
	GenericNotification,
	GenericRequest,
	GenericResponse,
	renderer_service_server::RendererService as RendererServiceTrait,
};
use bbtree::BBTreeMap;

use super::super::{
	super::{
		super::{
			Contract::{ConnectionStream, RendererConnection, ServiceConfig},
			Protocol::{ValidateMethod, ValidateParameter},
		},
		SpawnRendererReadPump,
	},
	ServiceRendererService,
};
use crate::dev_log;
