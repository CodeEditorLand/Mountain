//! # LibraryMountain::RPC::Cocoon::CocoonService::SpawnChannelReadPump: detached channel read pump
//!
//! ## Contract
//!
//! - `Fn(<Service>, <ChannelID>, <Inbound>, <OutTx>) -> ()`: spawns a task that
//!   reads `Envelope` frames from `Inbound`; notifications go to
//!   `GenericNotification::Dispatcher::Fn`, requests go to
//!   `GenericRequest::Dispatcher::Fn` and their responses are pushed through
//!   `OutTx`; dispatcher errors become `RPCError` responses.
//! - `MUST` remove the `CHANNEL_REGISTRY` entry when the pump exits (mechanism:
//!   unconditional `CHANNEL_REGISTRY.remove` after the loop).
//! - Refuses unexpected `Response` frames by logging and dropping them; treats
//!   `Cancel` as a deliberate no-op (mechanism: `match`).
//! - Ends the pump on a stream error or a closed `OutTx` receiver.
//! - Under `ReactorSessions` the pump delegates to `ChannelSession::Run`:
//!   notifications and requests run as independent tasks bounded by a
//!   per-stream semaphore, while `Cancel` remains a deliberate no-op.
//! - Under `ReactorRPC`, notification and request dispatcher results are never
//!   discarded: a notification error is counted at the transport boundary and
//!   logged with its method/status while the loop continues; a request error is
//!   counted and logged with its method/id/status and still answered with a
//!   structured `RPCError` response frame; an outbound send failure is counted
//!   before the pump exits. The fixed-size boundary counters live in `Boundary`
//!   (`Boundary::Shared()` / `Counters::Snapshot`). The dispatchers already
//!   record handler outcomes in `ReactorRPC::Observe`, so the pump does not
//!   double-record them.
//!
//! ## Limits
//!
//! - Does not await the spawned task or propagate its errors to the caller.
//! - Does not support cancellation of an in-flight request (`Cancel` is ignored
//!   in both modes).
//! - Error responses carry the status code and message with empty `data`.
//! - Without `ReactorRPC` the pump keeps its original discarding behaviour and
//!   compiles no boundary accounting.
//! - Boundary counters are cumulative in-process atomics only; they never
//!   retain per-method history or reset.

/// Spawns the read pump that dispatches inbound envelopes for one channel.
pub(crate) fn Fn(
	Service: super::super::CocoonCocoonService,

	ChannelID: u64,

	mut Inbound: tonic::Streaming<Vine::Generated::Envelope>,

	OutTx: mpsc::Sender<Vine::Generated::Envelope>,
) {
	#[cfg(feature = "ReactorSessions")]
	{
		Hosted::Execution::Spawn::Tauri(
			Hosted::Execution::Lane::ExecutionLane::Background,
			super::ChannelSession::Run(Service, ChannelID, Inbound, OutTx),
		);

		return;
	}

	#[cfg(not(feature = "ReactorSessions"))]
	{
		Hosted::Execution::Spawn::Tauri(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				while let Some(FrameResult) = Inbound.next().await {
					let Frame = M!(Take_Ok(FrameResult, F, Status, {
						dev_log!(
							"cocoon",
							"[CocoonService] channel_id={} inbound error: {}",
							ChannelID,
							Status
						);

						break;
					}));

					match M!(Take_Some_Or(Frame.payload, P, continue)) {
						Payload::Notification(N) => {
							#[cfg(feature = "ReactorRPC")]
							{
								let Method = N.method.clone();

								let Result_ =
									super::GenericNotification::Dispatcher::Fn(
										&Service,
										tonic::Request::new(N),
									)
									.await;

								Boundary::Handle_Notification_Result(
									Boundary::Shared(),
									ChannelID,
									&Method,
									Result_,
								);
							}

							#[cfg(not(feature = "ReactorRPC"))]
							{
								// Reuse the unary notification dispatcher
								// verbatim.
								let _ =
									super::GenericNotification::Dispatcher::Fn(
										&Service,
										tonic::Request::new(N),
									)
									.await;
							}
						},
						Payload::Request(R) => {
							let RequestID = R.request_identifier;

							#[cfg(feature = "ReactorRPC")]
							let Method = R.method.clone();

							// Reuse the unary request dispatcher; wrap the
							// result into a Response envelope and push it back.

							let DispatchResult =
								super::GenericRequest::Dispatcher::Fn(
									&Service,
									tonic::Request::new(R),
								)
								.await;

							#[cfg(feature = "ReactorRPC")]
							if let Err(Status) = &DispatchResult {
								Boundary::Request_Failed(
									Boundary::Shared(),
									ChannelID,
									&Method,
									RequestID,
									Status,
								);
							}

							match OutTx
								.send(match DispatchResult {
									Ok(gRPCResponse) => {
										Envelope {
											channel_id: ChannelID,
											payload: Some(Payload::Response(
												gRPCResponse.into_inner(),
											)),
										}
									},
									Err(Status) => {
										Envelope {
											channel_id: ChannelID,
											payload: Some(Payload::Response(
												GenericResponse {
													error: Some(RPCError {
														code: Status.code()
															as i32,
														data: Vec::new(),
														message: Status
															.message()
															.to_string(),
													}),
													request_identifier:
														RequestID,
													result: Vec::new(),
												},
											)),
										}
									},
								})
								.await
							{
								Ok(()) => {},
								Err(_) => {
									#[cfg(feature = "ReactorRPC")]
									{
										Boundary::Outbound_Failed(
											Boundary::Shared(),
										);

										dev_log!(
											"cocoon",
											"warn: [CocoonService] channel_id={} \
										 request id={} '{}': outbound response \
										 channel closed",
											ChannelID,
											RequestID,
											Method
										);
									}

									break; /* Receiver closed - peer disconnected. */
								},
							}
						},
						Payload::Response(_) => {
							// Responses on the Mountain-inbound direction are
							// unexpected; drop silently.
							dev_log!(
								"cocoon",
								"[CocoonService] channel_id={} unexpected Response \
							 frame; ignored",
								ChannelID
							);
						},
						Payload::Cancel(_) => {
							// Best-effort cancel; the unary path has no cancel
							// support so this is a deliberate no-op.
						},
					}
				}

				// Pump exited - remove the registry entry so stale senders are
				// not retained.
				super::super::CHANNEL_REGISTRY::Const.remove(&ChannelID);

				dev_log!(
					"cocoon",
					"[CocoonService] open_channel_from_mountain channel_id={} \
				 closed",
					ChannelID
				);
			},
		);
	}

	use Vine::Generated::{
		Envelope,
		GenericResponse,
		RPCError,
		envelope::Payload,
	};
	use futures_util::StreamExt;
}

/// Bounded transport-boundary accounting for the Mountain→Cocoon direction.
///
/// Only compiled under `ReactorRPC`; without the feature the pump keeps its
/// original discarding behaviour.
#[cfg(feature = "ReactorRPC")]
pub(crate) mod Boundary {
	use std::sync::atomic::{AtomicU64, Ordering};

	use tonic::Status;
	use Vine::Generated::Empty;

	use crate::{
		RPC::ReactorRPC::{
			Classify,
			Observe::{Outcome, Shared as ObserveShared},
		},
		dev_log,
	};

	/// Fixed-size cumulative counters for transport-boundary failures.
	///
	/// Every field is one atomic; there are no per-method maps, queues or
	/// buffers, so memory stays constant regardless of traffic.
	pub(crate) struct Counters {
		NotificationFailures: AtomicU64,

		NotificationDrops: AtomicU64,

		RequestFailures: AtomicU64,

		RequestRejections: AtomicU64,

		OutboundFailures: AtomicU64,

		TaskPanics: AtomicU64,
	}

	/// Copy of one counter set for diagnostics and tests.
	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
	pub(crate) struct BoundarySnapshot {
		pub(crate) NotificationFailures: u64,

		pub(crate) NotificationDrops: u64,

		pub(crate) RequestFailures: u64,

		pub(crate) RequestRejections: u64,

		pub(crate) OutboundFailures: u64,

		pub(crate) TaskPanics: u64,
	}

	impl Counters {
		/// Build a zeroed counter set.
		pub(crate) const fn New() -> Self {
			Self {
				NotificationFailures: AtomicU64::new(0),

				NotificationDrops: AtomicU64::new(0),

				RequestFailures: AtomicU64::new(0),

				RequestRejections: AtomicU64::new(0),

				OutboundFailures: AtomicU64::new(0),

				TaskPanics: AtomicU64::new(0),
			}
		}

		/// Increment one counter and return its new value.
		fn Bump(Counter: &AtomicU64) -> u64 {
			Counter.fetch_add(1, Ordering::Relaxed).wrapping_add(1)
		}

		/// Copy the current counter values.
		pub(crate) fn Snapshot(&self) -> BoundarySnapshot {
			BoundarySnapshot {
				NotificationFailures: self
					.NotificationFailures
					.load(Ordering::Relaxed),

				NotificationDrops: self
					.NotificationDrops
					.load(Ordering::Relaxed),

				RequestFailures: self.RequestFailures.load(Ordering::Relaxed),

				RequestRejections: self
					.RequestRejections
					.load(Ordering::Relaxed),

				OutboundFailures: self.OutboundFailures.load(Ordering::Relaxed),

				TaskPanics: self.TaskPanics.load(Ordering::Relaxed),
			}
		}
	}

	/// Process-wide counters for this direction.
	static BOUNDARY: Counters = Counters::New();

	/// The process-wide boundary counters.
	pub(crate) fn Shared() -> &'static Counters { &BOUNDARY }

	/// Count one failed notification dispatch at the transport boundary and
	/// log it with the method and error.
	///
	/// The notification dispatcher already records the handler failure in
	/// `ReactorRPC::Observe` under this feature, so the pump adds boundary
	/// accounting without double-recording the ledger outcome. The caller
	/// keeps the channel loop running: notifications are fire-and-forget and
	/// have no response frame to fail.
	pub(crate) fn Notification_Failed(
		counters: &Counters,

		channel_id: u64,

		method: &str,

		status: &Status,
	) {
		Counters::Bump(&counters.NotificationFailures);

		dev_log!(
			"cocoon",
			"warn: [CocoonService] channel_id={} notification '{}' failed at \
			 the transport boundary: {}",
			channel_id,
			method,
			status
		);
	}

	/// Handle one notification dispatch result: success is acknowledged, an
	/// error is counted and logged, and the loop continues either way.
	pub(crate) fn Handle_Notification_Result(
		counters: &Counters,

		channel_id: u64,

		method: &str,

		result: Result<tonic::Response<Empty>, Status>,
	) {
		if let Err(Status) = result {
			Notification_Failed(counters, channel_id, method, &Status);
		}
	}

	/// Count one notification dropped by the pending cap and record it as a
	/// failed notification outcome in the bounded ReactorRPC registry.
	pub(crate) fn Notification_Dropped(counters: &Counters, method: &str) {
		Counters::Bump(&counters.NotificationDrops);

		ObserveShared().RecordNotification(
			method,
			Classify::Notification(method, false),
			Outcome::Failed,
		);
	}

	/// Count one request rejected before dispatch (duplicate in-flight id or
	/// session full) and record it as a failed request outcome.
	pub(crate) fn Request_Rejected(counters: &Counters, method: &str) {
		Counters::Bump(&counters.RequestRejections);

		ObserveShared().RecordRequest(
			method,
			Classify::Request(method, false),
			Outcome::Failed,
		);
	}

	/// Count one failed request dispatch at the transport boundary and log it
	/// with method, request id and error.
	///
	/// The request dispatcher already recorded the failure in
	/// `ReactorRPC::Observe`; the caller still sends the structured error frame
	/// built from `status` to the peer.
	pub(crate) fn Request_Failed(
		counters: &Counters,

		channel_id: u64,

		method: &str,

		request_id: u64,

		status: &Status,
	) {
		Counters::Bump(&counters.RequestFailures);

		dev_log!(
			"cocoon",
			"warn: [CocoonService] channel_id={} request id={} '{}' failed at \
			 the transport boundary: {}",
			channel_id,
			request_id,
			method,
			status
		);
	}

	/// Count one outbound frame that could not be handed to the peer.
	pub(crate) fn Outbound_Failed(counters: &Counters) {
		Counters::Bump(&counters.OutboundFailures);
	}

	/// Count one session task that ended abnormally.
	pub(crate) fn Task_Abnormal(counters: &Counters) {
		Counters::Bump(&counters.TaskPanics);
	}
}

#[cfg(all(test, feature = "ReactorRPC"))]
mod Test {
	use tonic::{Response, Status};
	use Vine::Generated::Empty;

	use super::Boundary::{
		Counters,
		Handle_Notification_Result,
		Notification_Dropped,
		Notification_Failed,
		Outbound_Failed,
		Request_Failed,
		Request_Rejected,
		Task_Abnormal,
	};
	use crate::RPC::ReactorRPC::Snapshot;

	/// Per-method statistics from a ledger report, or zeroed defaults.
	fn Stats(
		report: &Reactor::Routing::ObservationReport::ObservationReport,

		method: &str,
	) -> Reactor::Routing::EndpointStats::EndpointStats {
		report
			.endpoints
			.iter()
			.find(|(name, _)| name == method)
			.map(|(_, stats)| stats.clone())
			.unwrap_or_default()
	}

	#[test]
	fn NotificationFailureIsCountedAndLoopContinues() {
		static LOCAL: Counters = Counters::New();

		let method = "reactor-rpc-test.cocoon.pump.notification";

		Handle_Notification_Result(
			&LOCAL,
			7,
			method,
			Err(Status::internal("secret store offline")),
		);

		assert_eq!(LOCAL.Snapshot().NotificationFailures, 1);

		// A following success must not fail or reset the cumulative counter.
		Handle_Notification_Result(
			&LOCAL,
			7,
			method,
			Ok(Response::new(Empty {})),
		);

		assert_eq!(LOCAL.Snapshot().NotificationFailures, 1);

		Notification_Failed(&LOCAL, 7, method, &Status::unavailable("again"));

		let snapshot = LOCAL.Snapshot();

		assert_eq!(snapshot.NotificationFailures, 2);

		assert_eq!(snapshot.RequestFailures, 0);
	}

	#[test]
	fn DroppedNotificationIsRecordedAsFailedInSharedRegistry() {
		static LOCAL: Counters = Counters::New();

		let method = "reactor-rpc-test.cocoon.pump.dropped";

		Notification_Dropped(&LOCAL, method);

		assert_eq!(LOCAL.Snapshot().NotificationDrops, 1);

		let snapshot = Snapshot::Fn();

		let stats = Stats(&snapshot.Body.notifications, method);

		assert_eq!(stats.failed, 1);

		assert_eq!(stats.delivered, 0);
	}

	#[test]
	fn RejectedRequestIsRecordedAsFailedInSharedRegistry() {
		static LOCAL: Counters = Counters::New();

		let method = "reactor-rpc-test.cocoon.pump.rejected";

		Request_Rejected(&LOCAL, method);

		assert_eq!(LOCAL.Snapshot().RequestRejections, 1);

		let snapshot = Snapshot::Fn();

		let stats = Stats(&snapshot.Body.requests, method);

		assert_eq!(stats.failed, 1);

		assert_eq!(stats.delivered, 0);
	}

	#[test]
	fn RequestFailureIsCountedAtBoundary() {
		static LOCAL: Counters = Counters::New();

		Request_Failed(
			&LOCAL,
			9,
			"reactor-rpc-test.cocoon.pump.request",
			42,
			&Status::internal("handler failed"),
		);

		let snapshot = LOCAL.Snapshot();

		assert_eq!(snapshot.RequestFailures, 1);

		assert_eq!(snapshot.NotificationFailures, 0);

		assert_eq!(snapshot.OutboundFailures, 0);
	}

	#[test]
	fn OutboundAndTaskCountersAreFixedSizeAndCumulative() {
		static LOCAL: Counters = Counters::New();

		for _ in 0..1000 {
			Outbound_Failed(&LOCAL);
		}

		for _ in 0..250 {
			Task_Abnormal(&LOCAL);
		}

		let snapshot = LOCAL.Snapshot();

		assert_eq!(snapshot.OutboundFailures, 1000);

		assert_eq!(snapshot.TaskPanics, 250);

		assert_eq!(snapshot.RequestFailures, 0);

		assert_eq!(snapshot.NotificationFailures, 0);

		assert_eq!(snapshot.NotificationDrops, 0);

		assert_eq!(snapshot.RequestRejections, 0);
	}
}

use tokio::sync::mpsc;

use crate::dev_log;
