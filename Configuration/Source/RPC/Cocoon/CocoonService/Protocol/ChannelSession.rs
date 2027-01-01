//! # LibraryMountain::RPC::Cocoon::CocoonService::Protocol::ChannelSession: bounded concurrent channel session
//!
//! ## Contract
//!
//! - `ProtocolChannelSession`: typed per-connection controller for one
//!   `open_channel_from_mountain` stream. It owns the bounded outbound sender,
//!   the concurrency `tokio::sync::Semaphore`, the tracked in-flight request
//!   ids, the shutdown token and the spawned `JoinSet`.
//! - `Run`: feature-on read pump. It keeps reading `Envelope` frames while
//!   notifications and requests execute as independent tasks. Notifications go
//!   to `GenericNotification::Dispatcher::Fn`; requests go to
//!   `GenericRequest::Dispatcher::Fn` and their responses (carrying the
//!   request's `RequestIdentifier`) are pushed through the bounded `OutTx`.
//!   `Response` frames are logged and ignored; `Cancel` frames remain a
//!   deliberate no-op as in the sequential pump. Stream end cancels tracked
//!   operation tokens, aborts and joins every task, removes the
//!   `CHANNEL_REGISTRY` entry and logs the close.
//! - Under `ReactorRPC`, dispatcher results are never discarded: a notification
//!   dispatch error is counted at the transport boundary and logged with its
//!   method/status while the session keeps running (the dispatcher already
//!   recorded the failed handler outcome in `ReactorRPC::Observe`); a request
//!   dispatch error is counted and logged with method/id/status and still
//!   answered with a structured `RPCError` response frame; a notification
//!   dropped by the pending cap or a request rejected by the admission cap is
//!   recorded as `Failed` in the bounded `ReactorRPC::Observe` registry; an
//!   outbound send failure or abnormal task exit is counted. Boundary counters
//!   are fixed-size atomics in `SpawnChannelReadPump::Boundary`.
//!
//! ## Limits
//!
//! - Only compiled under `ReactorSessions`; without the feature the sequential
//!   `SpawnChannelReadPump::Fn` body runs unchanged.
//! - `Cancel` is not honoured here: explicit generic routes never register a
//!   cancellation token, so there is no pump-owned token table to fire.
//! - A duplicate in-flight `RequestIdentifier` is refused with a `-32000` error
//!   response instead of replacing the tracked operation.
//! - Notifications beyond `MaxPendingNotifications` are dropped with a warning.
//! - Without `ReactorRPC` dispatcher results are discarded exactly as before
//!   and no boundary accounting is compiled.
//! - Boundary counters are cumulative in-process atomics only; they retain no
//!   per-method history and never reset.

/// Maximum concurrently executing request/notification tasks per stream.
const MaxConcurrent: usize = 16;

/// Maximum admitted in-flight requests per stream (executing plus queued).
const MaxAdmitted: usize = 64;

/// Maximum pending notification tasks per stream.
const MaxPendingNotifications: usize = 64;

/// Per-connection concurrent channel session controller.
struct ProtocolChannelSession {
	/// Registry channel id carried on every outbound `Envelope`.
	ChannelID: u64,

	/// Bounded outbound `Envelope` sender shared with request tasks.
	OutTx: tokio::sync::mpsc::Sender<Envelope>,

	/// Bounds concurrently executing request and notification tasks.
	Permits: Arc<tokio::sync::Semaphore>,

	/// Tracked in-flight request ids (executing plus queued).
	InFlight: Arc<parking_lot::Mutex<BBTreeSet<u64>>>,

	/// Pending notification tasks, capped by `MaxPendingNotifications`.
	PendingNotifications: Arc<std::sync::atomic::AtomicUsize>,

	/// Cancelled when the pump exits or the outbound sink closes.
	Closed: tokio_util::sync::CancellationToken,

	/// Spawned request and notification tasks reaped by the pump loop.
	Tasks: tokio::task::JoinSet<()>,
}

/// Removes a request id from the tracked in-flight set when its task exits.
struct RequestGuard {
	InFlight: Arc<parking_lot::Mutex<BBTreeSet<u64>>>,

	RequestID: u64,
}

impl Drop for RequestGuard {
	fn drop(&mut self) { self.InFlight.lock().remove(&self.RequestID); }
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

impl ProtocolChannelSession {
	/// Builds a session controller for one channel.
	fn New(ChannelID: u64, OutTx: tokio::sync::mpsc::Sender<Envelope>) -> Self {
		Self {
			ChannelID,

			OutTx,

			Permits: Arc::new(tokio::sync::Semaphore::new(MaxConcurrent)),

			InFlight: Arc::new(parking_lot::Mutex::new(BBTreeSet::new())),

			PendingNotifications: Arc::new(
				std::sync::atomic::AtomicUsize::new(0),
			),

			Closed: tokio_util::sync::CancellationToken::new(),

			Tasks: tokio::task::JoinSet::new(),
		}
	}

	/// Reaps finished tasks without waiting so completed entries leave the
	/// `JoinSet`.
	fn Reap(&mut self) {
		while let Some(Result_) = self.Tasks.try_join_next() {
			if let Err(Error) = Result_ {
				#[cfg(feature = "ReactorRPC")]
				super::SpawnChannelReadPump::Boundary::Task_Abnormal(
					super::SpawnChannelReadPump::Boundary::Shared(),
				);

				dev_log!(
					"cocoon",
					"warn: [CocoonService] channel_id={} session task ended \
					 abnormally: {}",
					self.ChannelID,
					Error
				);
			}
		}
	}

	/// Sends one response envelope through the bounded outbound sender.
	async fn Send_Response(&self, Response: GenericResponse) {
		let Frame = Envelope {
			channel_id: self.ChannelID,

			payload: Some(Payload::Response(Response)),
		};

		if self.OutTx.send(Frame).await.is_err() {
			#[cfg(feature = "ReactorRPC")]
			{
				super::SpawnChannelReadPump::Boundary::Outbound_Failed(
					super::SpawnChannelReadPump::Boundary::Shared(),
				);

				dev_log!(
					"cocoon",
					"warn: [CocoonService] channel_id={} outbound response \
					 dropped: channel closed",
					self.ChannelID
				);
			}

			self.Closed.cancel();
		}
	}

	/// Tracks one request frame and spawns its independent task.
	async fn Spawn_Request(
		&mut self,

		Service: CocoonService,

		RequestData: GenericRequest,
	) {
		let RequestIdentifier = RequestData.request_identifier;

		#[cfg(feature = "ReactorRPC")]
		let Method = RequestData.method.clone();

		let Inserted = {
			let mut InFlight = self.InFlight.lock();

			InFlight.len() < MaxAdmitted && InFlight.insert(RequestIdentifier)
		};

		if !Inserted {
			let AlreadyInFlight =
				self.InFlight.lock().contains(&RequestIdentifier);

			dev_log!(
				"cocoon",
				"warn: [CocoonService] channel_id={} rejecting request id \
				 {}: {}",
				self.ChannelID,
				RequestIdentifier,
				if AlreadyInFlight {
					"duplicate in-flight identifier"
				} else {
					"session full"
				}
			);

			#[cfg(feature = "ReactorRPC")]
			super::SpawnChannelReadPump::Boundary::Request_Rejected(
				super::SpawnChannelReadPump::Boundary::Shared(),
				&Method,
			);

			self.Send_Response(GenericResponse {
				error: Some(RPCError {
					code: -32000,

					data: Vec::new(),

					message: if AlreadyInFlight {
						format!(
							"Request identifier {} is already in flight",
							RequestIdentifier
						)
					} else {
						"Cocoon session is busy: too many in-flight requests"
							.to_string()
					},
				}),

				request_identifier: RequestIdentifier,

				result: Vec::new(),
			})
			.await;

			return;
		}

		let ChannelID = self.ChannelID;

		let OutTx = self.OutTx.clone();

		let Permits = self.Permits.clone();

		let InFlight = self.InFlight.clone();

		let Closed = self.Closed.clone();

		self.Tasks.spawn(async move {
			let _RequestGuard =
				RequestGuard { InFlight, RequestID: RequestIdentifier };

			let Permit = tokio::select! {
				biased;

				_ = Closed.cancelled() => return,

				Permit = Permits.acquire_owned() => Permit,
			};

			let Ok(_Permit) = Permit else {
				return;
			};

			let DispatchResult = super::GenericRequest::Dispatcher::Fn(
				&Service,
				tonic::Request::new(RequestData),
			)
			.await;

			#[cfg(feature = "ReactorRPC")]
			if let Err(Status) = &DispatchResult {
				super::SpawnChannelReadPump::Boundary::Request_Failed(
					super::SpawnChannelReadPump::Boundary::Shared(),
					ChannelID,
					&Method,
					RequestIdentifier,
					Status,
				);
			}

			if OutTx
				.send(Envelope {
					channel_id: ChannelID,

					payload: Some(Payload::Response(match DispatchResult {
						Ok(gRPCResponse) => gRPCResponse.into_inner(),

						Err(Status) => {
							GenericResponse {
								error: Some(RPCError {
									code: Status.code() as i32,

									data: Vec::new(),

									message: Status.message().to_string(),
								}),

								request_identifier: RequestIdentifier,

								result: Vec::new(),
							}
						},
					})),
				})
				.await
				.is_err()
			{
				#[cfg(feature = "ReactorRPC")]
				{
					super::SpawnChannelReadPump::Boundary::Outbound_Failed(
						super::SpawnChannelReadPump::Boundary::Shared(),
					);

					dev_log!(
						"cocoon",
						"warn: [CocoonService] channel_id={} request id={} \
						 '{}': outbound response channel closed",
						ChannelID,
						RequestIdentifier,
						Method
					);
				}

				Closed.cancel();
			}
		});
	}

	/// Spawns one independent notification task bounded by the session
	/// semaphore and pending-notification cap.
	fn Spawn_Notification(
		&mut self,

		Service: CocoonService,

		Notification: GenericNotification,
	) {
		let Pending = self
			.PendingNotifications
			.fetch_add(1, std::sync::atomic::Ordering::AcqRel);

		if Pending >= MaxPendingNotifications {
			self.PendingNotifications
				.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);

			dev_log!(
				"cocoon",
				"warn: [CocoonService] channel_id={} dropping notification \
				 '{}': too many pending notifications",
				self.ChannelID,
				Notification.method
			);

			#[cfg(feature = "ReactorRPC")]
			super::SpawnChannelReadPump::Boundary::Notification_Dropped(
				super::SpawnChannelReadPump::Boundary::Shared(),
				&Notification.method,
			);

			return;
		}

		let Permits = self.Permits.clone();

		let Closed = self.Closed.clone();

		let Pending = self.PendingNotifications.clone();

		#[cfg(feature = "ReactorRPC")]
		let ChannelID = self.ChannelID;

		#[cfg(feature = "ReactorRPC")]
		let Method = Notification.method.clone();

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

			#[cfg(feature = "ReactorRPC")]
			{
				let Result_ = super::GenericNotification::Dispatcher::Fn(
					&Service,
					tonic::Request::new(Notification),
				)
				.await;

				super::SpawnChannelReadPump::Boundary::Handle_Notification_Result(
					super::SpawnChannelReadPump::Boundary::Shared(),

					ChannelID,

					&Method,

					Result_,
				);
			}

			#[cfg(not(feature = "ReactorRPC"))]
			{
				// swallow-policy: justified: notification dispatcher
				// acknowledges Ok(Empty) on every non-reactor path; unknown
				// methods are logged by the dispatcher
				let _ = super::GenericNotification::Dispatcher::Fn(
					&Service,
					tonic::Request::new(Notification),
				)
				.await;
			}
		});
	}

	/// Cancels tracked operation tokens, aborts and joins every task, and
	/// removes any operation entry a task left registered.
	async fn Shutdown(&mut self, Service: &CocoonService) {
		self.Closed.cancel();

		let RequestIDs: Vec<u64> =
			{ self.InFlight.lock().iter().copied().collect() };

		for RequestID in &RequestIDs {
			if let Some(Token) = Service.ActiveOperations.get_cloned(RequestID)
			{
				Token.cancel();
			}
		}

		self.Tasks.abort_all();

		while self.Tasks.join_next().await.is_some() {}

		for RequestID in &RequestIDs {
			let _ = Service.ActiveOperations.remove(RequestID);
		}

		self.InFlight.lock().clear();
	}
}

/// Feature-on read pump for one Mountain→Cocoon `Envelope` stream.
pub(super) async fn Run(
	Service: CocoonService,

	ChannelID: u64,

	mut Inbound: tonic::Streaming<Envelope>,

	OutTx: tokio::sync::mpsc::Sender<Envelope>,
) {
	let mut Session = ProtocolChannelSession::New(ChannelID, OutTx);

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
					"cocoon",
					"[CocoonService] channel_id={} inbound error: {}",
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
			Payload::Notification(Notification) => {
				Session.Spawn_Notification(Service.clone(), Notification);
			},

			Payload::Request(RequestData) => {
				Session.Spawn_Request(Service.clone(), RequestData).await;
			},

			Payload::Response(_) => {
				dev_log!(
					"cocoon",
					"[CocoonService] channel_id={} unexpected Response frame; \
					 ignored",
					ChannelID
				);
			},

			Payload::Cancel(_) => {
				// Deliberate no-op preserved from the sequential pump.
			},
		}

		Session.Reap();
	}

	Session.Shutdown(&Service).await;

	super::super::CHANNEL_REGISTRY::Const.remove(&ChannelID);

	dev_log!(
		"cocoon",
		"[CocoonService] open_channel_from_mountain channel_id={} closed",
		ChannelID
	);
}

use std::sync::Arc;

use futures_util::StreamExt;
use Vine::Generated::{
	Envelope,
	GenericNotification,
	GenericRequest,
	GenericResponse,
	RPCError,
	envelope::Payload,
};
use bbtree::unsync::BBTreeSet;

use super::super::CocoonCocoonService as CocoonService;
use crate::dev_log;
