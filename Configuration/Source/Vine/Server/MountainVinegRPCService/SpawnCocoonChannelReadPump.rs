//! # LibraryMountain::Vine::Server::MountainVinegRPCService::SpawnCocoonChannelReadPump: Cocoon stream pump
//!
//! ## Contract
//!
//! - `Fn(Service, ChannelID, Inbound, OutTx)`: detached read pump for the
//!   Cocoon→Mountain bidirectional `Envelope` stream
//!   (`open_channel_from_cocoon`): Notification → `send_cocoon_notification`;
//!   Request → `process_cocoon_request` with the response pushed back via
//!   `OutTx`; Response → unexpected on this direction, logged and dropped;
//!   Cancel → `cancel_operation`. Removes the `CHANNEL_REGISTRY` entry when the
//!   stream closes so stale senders are not retained.
//! - Under `ReactorSessions` the pump delegates to `CocoonSession::Run`:
//!   requests and notifications run as independent tasks bounded by a
//!   per-stream semaphore, while `Cancel` frames are still handled inline by
//!   calling `cancel_operation`.
//! - Under `ReactorRPC`, request and notification results are never discarded:
//!   a notification error is recorded as `Failed` in the bounded
//!   `ReactorRPC::Observe` registry, counted at the transport boundary and
//!   logged with method/status while the loop continues; a request answered
//!   with an in-band `RPCError` frame or a gRPC `Status` error is recorded in
//!   the registry (`Failed`, or `Unknown`/`Gap` for `-32601`), counted and
//!   logged with method/request id/error before the error frame is sent to the
//!   peer. The fixed-size boundary counters live in `Boundary`
//!   (`Boundary::Shared()` / `Counters::Snapshot`).
//!
//! ## Limits
//!
//! - Runs on `tauri::async_runtime::spawn`. Without `ReactorSessions` frames
//!   are handled sequentially; with it at most 16 request/notification tasks
//!   execute concurrently and at most 64 requests are admitted per stream.
//! - Without `ReactorRPC` the pumps keep their original discarding behaviour
//!   and compile no boundary accounting.
//! - Boundary counters are cumulative in-process atomics only; they retain no
//!   per-method history and never reset.

/// Detached read pump for the Cocoon→Mountain bidirectional `Envelope`
/// stream (`open_channel_from_cocoon`). Mirrors
/// `RPC::CocoonService::SpawnChannelReadPump` for the `MountainService`
/// context: Notification → `send_cocoon_notification`; Request →
/// `process_cocoon_request` with the response pushed back via the outbound
/// sender; Response → unexpected on this direction, logged and dropped;
/// Cancel → `cancel_operation` (fires the matching `ActiveOperations`
/// token). Removes the `CHANNEL_REGISTRY` entry when the stream closes so
/// stale senders are not retained.
pub async fn Fn(
	Service: MountainVinegRPCService,

	ChannelID: u64,

	mut Inbound: tonic::Streaming<Vine::Generated::Envelope>,

	OutTx: tokio::sync::mpsc::Sender<Vine::Generated::Envelope>,
) {
	#[cfg(feature = "ReactorSessions")]
	{
		Hosted::Execution::Spawn::Tauri(
			Hosted::Execution::Lane::ExecutionLane::Background,
			super::CocoonSession::Run(Service, ChannelID, Inbound, OutTx),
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
							"grpc",
							"[MountainVinegRPCService] channel_id={} inbound error: {}",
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

								let Result_ = Service
									.send_cocoon_notification(Request::new(N))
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
								let _ = Service
									.send_cocoon_notification(Request::new(N))
									.await;
							}
						},
						Payload::Request(R) => {
							let RequestIdentifier = R.request_identifier;

							#[cfg(feature = "ReactorRPC")]
							let Method = R.method.clone();

							let DispatchResult = Service
								.process_cocoon_request(Request::new(R))
								.await;

							#[cfg(feature = "ReactorRPC")]
							match &DispatchResult {
								Ok(gRPCResponse) => {
									if let Some(Error) =
										&gRPCResponse.get_ref().error
									{
										Boundary::Request_Error_Frame(
											Boundary::Shared(),
											ChannelID,
											&Method,
											RequestIdentifier,
											Error.code,
											&Error.message,
										);
									}
								},
								Err(Status) => {
									Boundary::Request_Failed(
										Boundary::Shared(),
										ChannelID,
										&Method,
										RequestIdentifier,
										Status,
									);
								},
							}

							if OutTx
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
														RequestIdentifier,
													result: Vec::new(),
												},
											)),
										}
									},
								})
								.await
								.is_err()
							{
								#[cfg(feature = "ReactorRPC")]
								{
									Boundary::Outbound_Failed(
										Boundary::Shared(),
									);

									dev_log!(
										"grpc",
										"warn: [MountainVinegRPCService] \
									 channel_id={} request id={} '{}': outbound \
									 response channel closed",
										ChannelID,
										RequestIdentifier,
										Method
									);
								}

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
							let _ =
								Service.cancel_operation(Request::new(C)).await;
						},
					}
				}

				crate::RPC::Cocoon::CocoonService::CHANNEL_REGISTRY::Const
					.remove(&ChannelID);

				dev_log!(
					"grpc",
					"[MountainVinegRPCService] open_channel_from_cocoon \
				 channel_id={} closed",
					ChannelID
				);
			},
		);
	}

	use futures_util::StreamExt;
	use Vine::Generated::{Envelope, envelope::Payload};
}

use tonic::Request;
use Vine::Generated::{
	GenericResponse,
	RPCError,
	mountain_service_server::MountainService as _,
};

use super::MountainVinegRPCService::MountainVinegRPCServiceMountainVinegRPCService as MountainVinegRPCService;
use crate::dev_log;

/// Bounded transport-boundary accounting for the Cocoon→Mountain direction.
///
/// Only compiled under `ReactorRPC`; without the feature the pumps keep their
/// original discarding behaviour.
#[cfg(feature = "ReactorRPC")]
pub(crate) mod Boundary {
	use std::sync::atomic::{AtomicU64, Ordering};

	use tonic::Status;
	use Vine::Generated::Empty;

	use crate::{
		RPC::ReactorRPC::{
			Classify::{self, Kind},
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

	/// Record one failed notification dispatch in the bounded ReactorRPC
	/// registry, count it at the transport boundary, and log it with method
	/// and error.
	///
	/// Notifications are fire-and-forget: the caller keeps the channel loop
	/// running because there is no response frame to fail.
	pub(crate) fn Notification_Failed(
		counters: &Counters,

		channel_id: u64,

		method: &str,

		status: &Status,
	) {
		Counters::Bump(&counters.NotificationFailures);

		ObserveShared().RecordNotification(
			method,
			Classify::Notification(method, false),
			Outcome::Failed,
		);

		dev_log!(
			"grpc",
			"warn: [MountainVinegRPCService] channel_id={} notification '{}' \
			 failed at the transport boundary: {}",
			channel_id,
			method,
			status
		);
	}

	/// Handle one notification dispatch result: success is acknowledged, an
	/// error is recorded, counted and logged, and the loop continues either
	/// way.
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

	/// Record one in-band structured request error frame in the bounded
	/// ReactorRPC registry, count it at the transport boundary, and log it
	/// with method, request id, code and message.
	///
	/// `-32601` is recorded as `Unknown`/`Gap` (mirroring
	/// `ReactorRPC::Request::Finish`) and every other code as `Failed`.
	pub(crate) fn Request_Error_Frame(
		counters: &Counters,

		channel_id: u64,

		method: &str,

		request_id: u64,

		code: i32,

		message: &str,
	) {
		Counters::Bump(&counters.RequestFailures);

		let Classification = Classify::Request(method, false);

		let Outcome_ = if code == -32601 {
			if Classification.kind == Kind::Gap {
				Outcome::Gap
			} else {
				Outcome::Unknown
			}
		} else {
			Outcome::Failed
		};

		ObserveShared().RecordRequest(method, Classification, Outcome_);

		dev_log!(
			"grpc",
			"warn: [MountainVinegRPCService] channel_id={} request id={} '{}' \
			 answered with error frame code={}: {}",
			channel_id,
			request_id,
			method,
			code,
			message
		);
	}

	/// Record one request whose dispatch returned a gRPC `Status` error,
	/// count it at the transport boundary, and log it with method, request id
	/// and error.
	///
	/// The caller still sends a structured error frame built from `status` to
	/// the peer.
	pub(crate) fn Request_Failed(
		counters: &Counters,

		channel_id: u64,

		method: &str,

		request_id: u64,

		status: &Status,
	) {
		Counters::Bump(&counters.RequestFailures);

		ObserveShared().RecordRequest(
			method,
			Classify::Request(method, false),
			Outcome::Failed,
		);

		dev_log!(
			"grpc",
			"warn: [MountainVinegRPCService] channel_id={} request id={} '{}' \
			 failed at the transport boundary: {}",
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
		Request_Error_Frame,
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
	fn NotificationFailureIsRecordedFailedInSharedRegistry() {
		static LOCAL: Counters = Counters::New();

		let method = "reactor-rpc-test.mountain.pump.notification";

		Handle_Notification_Result(
			&LOCAL,
			11,
			method,
			Err(Status::invalid_argument("Method name cannot be empty")),
		);

		assert_eq!(LOCAL.Snapshot().NotificationFailures, 1);

		let snapshot = Snapshot::Fn();

		let stats = Stats(&snapshot.Body.notifications, method);

		assert_eq!(stats.failed, 1);

		assert_eq!(stats.delivered, 0);

		// A following success must not fail or reset the cumulative counter.
		Handle_Notification_Result(
			&LOCAL,
			11,
			method,
			Ok(Response::new(Empty {})),
		);

		assert_eq!(LOCAL.Snapshot().NotificationFailures, 1);

		Notification_Failed(&LOCAL, 11, method, &Status::unavailable("again"));

		assert_eq!(LOCAL.Snapshot().NotificationFailures, 2);

		assert_eq!(Stats(&Snapshot::Fn().Body.notifications, method).failed, 2);
	}

	#[test]
	fn RequestStatusFailureIsRecordedFailedInSharedRegistry() {
		static LOCAL: Counters = Counters::New();

		let method = "reactor-rpc-test.mountain.pump.request.status";

		Request_Failed(
			&LOCAL,
			11,
			method,
			5,
			&Status::unavailable("transport down"),
		);

		assert_eq!(LOCAL.Snapshot().RequestFailures, 1);

		let snapshot = Snapshot::Fn();

		let stats = Stats(&snapshot.Body.requests, method);

		assert_eq!(stats.failed, 1);

		assert_eq!(stats.delivered, 0);
	}

	#[test]
	fn RequestErrorFrameIsRecordedFailedInSharedRegistry() {
		static LOCAL: Counters = Counters::New();

		let method = "reactor-rpc-test.mountain.pump.request.frame";

		Request_Error_Frame(
			&LOCAL,
			11,
			method,
			6,
			-32000,
			"downstream failure",
		);

		assert_eq!(LOCAL.Snapshot().RequestFailures, 1);

		let snapshot = Snapshot::Fn();

		let stats = Stats(&snapshot.Body.requests, method);

		assert_eq!(stats.failed, 1);

		assert_eq!(stats.gaps, 0);
	}

	#[test]
	fn RequestUnknownMethodFrameIsRecordedAsGap() {
		static LOCAL: Counters = Counters::New();

		let method = "reactor-rpc-test.mountain.pump.request.unknown";

		Request_Error_Frame(&LOCAL, 11, method, 7, -32601, "Method not found");

		assert_eq!(LOCAL.Snapshot().RequestFailures, 1);

		let snapshot = Snapshot::Fn();

		let stats = Stats(&snapshot.Body.requests, method);

		assert_eq!(stats.gaps, 1);

		assert_eq!(stats.failed, 0);
	}

	#[test]
	fn DroppedNotificationAndRejectedRequestAreRecordedFailed() {
		static LOCAL: Counters = Counters::New();

		let notification = "reactor-rpc-test.mountain.pump.dropped";

		Notification_Dropped(&LOCAL, notification);

		let request = "reactor-rpc-test.mountain.pump.rejected";

		Request_Rejected(&LOCAL, request);

		let snapshot = LOCAL.Snapshot();

		assert_eq!(snapshot.NotificationDrops, 1);

		assert_eq!(snapshot.RequestRejections, 1);

		let shared = Snapshot::Fn();

		assert_eq!(Stats(&shared.Body.notifications, notification).failed, 1);

		assert_eq!(Stats(&shared.Body.requests, request).failed, 1);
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