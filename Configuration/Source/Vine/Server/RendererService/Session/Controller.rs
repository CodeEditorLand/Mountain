//! # LibraryMountain::Vine::Server::RendererService::Session::Controller: per-connection concurrent renderer pump
//!
//! ## Contract
//!
//! - `SessionController`: typed per-connection session controller owning the
//!   connection, the bounded outbound sender, the concurrency semaphore, the
//!   shared `Admission::SessionAdmissionRow` table, the shutdown token and the
//!   spawned `JoinSet`.
//! - `Run(Service, Connection, Inbound)`: reads `Envelope` frames until the
//!   inbound stream ends or the outbound sink closes. `Request` frames are
//!   admitted inline (token registered before the task is spawned), then
//!   spawned as independent tasks; `Notification` frames spawn independent
//!   tasks; `Cancel` frames fire the matching admitted token inline; `Response`
//!   frames are logged and ignored.
//! - Each request task waits for a semaphore permit, races its dispatch against
//!   the session token (dropping the dispatch future on cancel), sends one
//!   `Response` envelope carrying its `RequestIdentifier` through the bounded
//!   outbound sender (awaiting capacity), and releases its admission entry on
//!   every exit path through a drop guard.
//! - On exit `Run` cancels every session and connection token, aborts and joins
//!   every spawned task, then calls `Service.Close_Connection`.
//!
//! ## Limits
//!
//! - Cancellation is cooperative at the dispatch `select!`; cooperative cancel
//!   verbs are not invoked.
//! - Requests beyond `Limits::MaxAdmitted` and notifications beyond
//!   `Limits::MaxPendingNotifications` are refused or dropped with an error or
//!   warning instead of applying backpressure to frame reads.
//! - A duplicate in-flight `RequestIdentifier` is refused with a `-32000` error
//!   response instead of replacing the existing token.

/// Per-connection concurrent renderer session controller.
pub(in super::super) struct SessionController {
	/// Connection whose outbound sender and cancellation table this session
	/// serves.
	Connection: Arc<RendererConnection::ContractRendererConnection>,

	/// Bounded outbound `Envelope` sender shared with request tasks.
	Outbound: tokio::sync::mpsc::Sender<Envelope>,

	/// Bounds concurrently executing request and notification tasks.
	Permits: Arc<tokio::sync::Semaphore>,

	/// Bounded in-flight request admission and cancellation table.
	Admission: Arc<parking_lot::Mutex<super::Admission::SessionAdmissionRow>>,

	/// Cancelled when the pump exits or the outbound sink closes.
	Closed: tokio_util::sync::CancellationToken,

	/// Pending notification tasks, capped by
	/// `Limits::MaxPendingNotifications`.
	PendingNotifications: Arc<std::sync::atomic::AtomicUsize>,

	/// Spawned request and notification tasks reaped by the pump loop.
	Tasks: tokio::task::JoinSet<()>,
}

/// Removes a request from the admission table and clears any connection token
/// left behind when its task exits (completion, cancel, abort or panic).
struct RequestGuard {
	Connection: Arc<RendererConnection::ContractRendererConnection>,

	Admission: Arc<parking_lot::Mutex<super::Admission::SessionAdmissionRow>>,

	RequestID: u64,
}

impl Drop for RequestGuard {
	fn drop(&mut self) {
		if let Some(Token) =
			self.Connection.ActiveOperations.get_cloned(&self.RequestID)
		{
			Token.cancel();

			self.Connection.ActiveOperations.remove(&self.RequestID);
		}

		let _ = self.Admission.lock().Complete(self.RequestID);
	}
}

/// Decrements the pending-notification count when a notification task exits.
struct NotificationGuard {
	Pending: Arc<std::sync::atomic::AtomicUsize>,
}

impl Drop for NotificationGuard {
	fn drop(&mut self) {
		self.Pending.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
	}
}

/// Builds the standard `-32800` cancellation response for a request.
fn Cancelled_Response(
	RequestIdentifier: u64,

	MethodName: &str,
) -> GenericResponse {
	let ErrorData = serde_json::to_vec(
		&serde_json::json!({ "detail": "cancelled via Cancel", "method": MethodName }),
	)
	.ok();

	ErrorResponse::Fn(
		RequestIdentifier,
		-32800,
		format!("Request '{}' cancelled", MethodName),
		ErrorData,
	)
}

/// Builds a `Response` envelope for one connection.
fn Response_Frame(ChannelID: u64, Response: GenericResponse) -> Envelope {
	Envelope {
		channel_id: ChannelID,

		payload: Some(EnvelopePayload::Response(Response)),
	}
}

impl SessionController {
	/// Builds a session controller for one attached renderer connection.
	fn New(
		Connection: Arc<RendererConnection::ContractRendererConnection>,

		Outbound: tokio::sync::mpsc::Sender<Envelope>,
	) -> Self {
		Self {
			Connection,

			Outbound,

			Permits: Arc::new(tokio::sync::Semaphore::new(
				super::Limits::MaxConcurrent,
			)),

			Admission: Arc::new(parking_lot::Mutex::new(
				super::Admission::SessionAdmissionRow::New(
					super::Limits::MaxAdmitted,
				),
			)),

			Closed: tokio_util::sync::CancellationToken::new(),

			PendingNotifications: Arc::new(
				std::sync::atomic::AtomicUsize::new(0),
			),

			Tasks: tokio::task::JoinSet::new(),
		}
	}

	/// Reaps finished tasks without waiting so completed entries leave the
	/// `JoinSet`.
	fn Reap(&mut self) {
		while let Some(Result_) = self.Tasks.try_join_next() {
			M!(Result_ |> Best_Effort(|Error| dev_log!(
				"grpc",

				"warn: [RendererService] channel_id={} session task \
				 ended abnormally: {}",
				self.Connection.ChannelID,

				Error
			)));
		}
	}

	/// Fires the session token for `RequestID`; returns whether it was known.
	fn Cancel(&mut self, RequestID: u64) -> bool {
		self.Admission.lock().Cancel(RequestID)
	}

	/// Sends one response envelope through the bounded outbound sender.
	async fn Send_Response(&self, Response: GenericResponse) {
		let Frame = Response_Frame(self.Connection.ChannelID, Response);

		if self.Outbound.send(Frame).await.is_err() {
			self.Closed.cancel();
		}
	}

	/// Admits one request frame inline and spawns its independent task.
	async fn Admit_Request(
		&mut self,

		Service: &RendererService,

		RequestData: GenericRequest,
	) {
		let RequestIdentifier = RequestData.request_identifier;

		let ChannelID = self.Connection.ChannelID;

		let Outcome = self.Admission.lock().Try_Admit(RequestIdentifier);

		match Outcome {
			super::Admission::Outcome::Admitted(Token) => {
				self.Spawn_Request(Service.clone(), RequestData, Token);
			},

			super::Admission::Outcome::Duplicate => {
				dev_log!(
					"grpc",
					"warn: [RendererService] channel_id={} duplicate \
					 in-flight request id {}; rejected",
					ChannelID,
					RequestIdentifier
				);

				self.Send_Response(ErrorResponse::Fn(
					RequestIdentifier,
					-32000,
					format!(
						"Request identifier {} is already in flight",
						RequestIdentifier
					),
					None,
				))
				.await;
			},

			super::Admission::Outcome::Full => {
				dev_log!(
					"grpc",
					"warn: [RendererService] channel_id={} session full ({} \
					 admitted); rejecting request id {}",
					ChannelID,
					super::Limits::MaxAdmitted,
					RequestIdentifier
				);

				self.Send_Response(ErrorResponse::Fn(
					RequestIdentifier,
					-32000,
					"Renderer session is busy: too many in-flight requests"
						.to_string(),
					None,
				))
				.await;
			},

			super::Admission::Outcome::Closed => {},
		}
	}

	/// Spawns one independent request task bound to the session token.
	fn Spawn_Request(
		&mut self,

		Service: RendererService,

		RequestData: GenericRequest,

		Token: tokio_util::sync::CancellationToken,
	) {
		let RequestIdentifier = RequestData.request_identifier;

		let MethodName = RequestData.method.clone();

		let ChannelID = self.Connection.ChannelID;

		let Connection = self.Connection.clone();

		let Outbound = self.Outbound.clone();

		let Permits = self.Permits.clone();

		let Admission = self.Admission.clone();

		let Closed = self.Closed.clone();

		self.Tasks.spawn(async move {
			let _RequestGuard = RequestGuard {
				Connection: Connection.clone(),

				Admission,

				RequestID: RequestIdentifier,
			};

			let Permit = tokio::select! {
				biased;

				_ = Closed.cancelled() => return,

				_ = Token.cancelled() => {
					let Frame = Response_Frame(
						ChannelID,

						Cancelled_Response(RequestIdentifier, &MethodName),
					);

					if Outbound.send(Frame).await.is_err() {
						Closed.cancel();
					}

					return;
				},

				Permit = Permits.acquire_owned() => match Permit {
					Ok(Permit) => Permit,

					Err(_) => return,
				},
			};

			let Response = if Token.is_cancelled() {
				Cancelled_Response(RequestIdentifier, &MethodName)
			} else {
				tokio::select! {
					biased;

					_ = Token.cancelled() => {
						if let Some(Active) = Connection
							.ActiveOperations
							.get_cloned(&RequestIdentifier)

						{
							Active.cancel();

							Connection.ActiveOperations.remove(&RequestIdentifier);
						}

						Cancelled_Response(RequestIdentifier, &MethodName)
					},

					Response = Service.Dispatch_Request(
						&Connection,

						RequestData,
					) => Response,
				}
			};

			if Outbound.send(Response_Frame(ChannelID, Response)).await.is_err()
			{
				Closed.cancel();
			}

			drop(Permit);
		});
	}

	/// Spawns one independent notification task bounded by the session
	/// semaphore and pending-notification cap.
	fn Spawn_Notification(
		&mut self,

		Service: RendererService,

		Notification: GenericNotification,
	) {
		let Pending = self
			.PendingNotifications
			.fetch_add(1, std::sync::atomic::Ordering::AcqRel);

		if Pending >= super::Limits::MaxPendingNotifications {
			self.PendingNotifications
				.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);

			dev_log!(
				"grpc",
				"warn: [RendererService] channel_id={} dropping notification \
				 '{}': too many pending notifications",
				self.Connection.ChannelID,
				Notification.method
			);

			return;
		}

		let Permits = self.Permits.clone();

		let Closed = self.Closed.clone();

		let Pending = self.PendingNotifications.clone();

		self.Tasks.spawn(async move {
			let _NotificationGuard = NotificationGuard { Pending };

			let Permit = tokio::select! {
				biased;

				_ = Closed.cancelled() => return,

				Permit = Permits.acquire_owned() => Permit,
			};

			let Ok(_Permit) = Permit else {
				return;
			};

			Service.Dispatch_Notification(Notification).await;
		});
	}

	/// Cancels every in-flight token, aborts and joins every task, then closes
	/// the connection.
	async fn Shutdown(&mut self, Service: &RendererService) {
		self.Closed.cancel();

		let _ = self.Admission.lock().Close();

		let _ = self.Connection.ActiveOperations.scan::<u64, ()>(
			..,
			|_Key, Token| {
				Token.cancel();

				std::ops::ControlFlow::Continue(())
			},
		);

		self.Tasks.abort_all();

		while self.Tasks.join_next().await.is_some() {}

		Service.Close_Connection(self.Connection.ChannelID);

		dev_log!(
			"grpc",
			"[RendererService] channel_id={} session closed",
			self.Connection.ChannelID
		);
	}
}

/// Feature-on read pump for one renderer `open_stream` connection.
pub(in super::super) async fn Run(
	Service: RendererService,

	Connection: Arc<RendererConnection::ContractRendererConnection>,

	mut Inbound: tonic::Streaming<Envelope>,
) {
	let ChannelID = Connection.ChannelID;

	let Some(Outbound) = Connection.Outbound.clone() else {
		Service.Close_Connection(ChannelID);

		return;
	};

	let mut Session = SessionController::New(Connection, Outbound);

	loop {
		let FrameResult = tokio::select! {
			biased;

			_ = Session.Closed.cancelled() => break,

			FrameResult = Inbound.next() => match FrameResult {
				Some(FrameResult) => FrameResult,

				None => break,
			},
		};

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
				Session.Spawn_Notification(Service.clone(), Notification);
			},

			EnvelopePayload::Request(RequestData) => {
				Session.Admit_Request(&Service, RequestData).await;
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

				if Session.Cancel(RequestID) {
					dev_log!(
						"grpc",
						"[RendererService] channel_id={} cancelled operation \
						 {}",
						ChannelID,
						RequestID
					);
				} else {
					dev_log!(
						"grpc",
						"warn: [RendererService] channel_id={} cannot cancel \
						 operation {}: not found",
						ChannelID,
						RequestID
					);
				}
			},
		}

		Session.Reap();
	}

	Session.Shutdown(&Service).await;
}

use std::sync::Arc;

use futures_util::StreamExt;
use Vine::Generated::{
	Envelope,
	GenericNotification,
	GenericRequest,
	GenericResponse,
	envelope::Payload as EnvelopePayload,
};

use super::super::{
	Contract::RendererConnection,
	Protocol::ErrorResponse,
	Service::RendererService::ServiceRendererService as RendererService,
};
use crate::dev_log;
