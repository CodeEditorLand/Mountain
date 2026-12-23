//! # LibraryMountain::Environment::IPCProvider: IPC provider
//!
//! ## Contract
//!
//! - `IPC::Provider::Trait` for `MountainEnvironment`:
//!   `SendNotificationToSideCar` is fire-and-forget and parks the notification
//!   in the bounded offline queue when the sidecar is not connected;
//!   `SendRequestToSideCar` is synchronous RPC with a caller timeout.
//! - `MUST` emit an OTLP span (`ipc.sidecar.notify` / `ipc.sidecar.request`)
//!   with sidecar, method and outcome attributes; requests at or over 250 ms
//!   log a `slow sidecar request` warning.
//! - Refuses Vine request errors (mechanism: `Result` returning `IPCError` with
//!   the error text); a request to a disconnected sidecar fails immediately
//!   (only notifications queue).
//! - `SendRequestToSideCarCancellable` forwards the caller's
//!   `tokio::sync::watch::Receiver<bool>` to Vine's
//!   `Client::SendRequest::Cancellable::Fn`, so flipping the signal cancels
//!   the in-flight RPC and returns `IPCError`; a cancelled call records the
//!   `cancelled` outcome.
//! - `SendRequestToSideCarWithPriority` admits requests through a per-sidecar
//!   priority dispatcher: lower `Priority` values are granted the next slot
//!   first, at most `MaxConcurrentSidecarRequests` requests run at once, and
//!   the slot is held until the request completes.
//! - `SendRequestToSideCarDeduplicated` coalesces identical in-flight
//!   `(sidecar, method, DeduplicationKey)` calls onto one Vine request and
//!   fans the cloned result out to every waiter; the entry is removed when the
//!   request settles.
//! - `SendNotificationBatchToSideCar` parks the whole batch under one offline
//!   queue admission when the sidecar is disconnected, or sends the entries in
//!   order when it is connected.
//! - `MUST` keep the priority dispatcher bounded per sidecar and release the
//!   permit when the request future ends (success, error or cancellation).
//!
//! ## Limits
//!
//! - Transport-level streaming is delegated to Vine's multiplexer
//!   (`Client::SendRequest` / `Client::SendNotification` prefer it under
//!   `LAND_VINE_STREAMING=1`); the `IPC::Provider::Trait` contract exposes only
//!   notification and request/reply, so this layer does not expose
//!   payload-chunk streaming or sidecar-to-main requests. Sidecar-to-main
//!   requests already flow through `Vine::Server` and the request handler
//!   installed by `MountainVinegRPCService`; adding provider-level streaming
//!   needs a Vine proto/trait extension.
//! - Notification delivery is best effort: queued notifications are dropped
//!   when the queue overflows or the sidecar does not connect in time.
//! - Batching is provider-level queue admission only; Vine's transport has no
//!   batch-notification frame, so a connected sidecar receives the entries as
//!   individual notifications in order.
//! - Priority controls admission order only; it does not preempt a request
//!   that is already in flight, and the queue wait is not counted against
//!   `TimeoutMilliseconds`.
//! - Deduplication coalesces only in-flight calls with an explicit key; a call
//!   after the first one settles starts a new request.
//! - Unix domain sockets are not supported: Vine's client/server endpoints are
//!   `host:port` TCP (`Client::Endpoint` and `Server::ValidateSocketAddress`
//!   parse `SocketAddr`), so a Unix-socket transport needs a Vine proto/client
//!   change.
//! - A priority waiter whose dispatcher task exits abnormally receives
//!   `IPCError`; the dispatcher is restarted on the next request.

use std::{
	collections::HashMap,
	sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicU64, Ordering},
	},
};

use Common::{Error::Common as Error_Common, IPC, IPC::Provider::Trait as _};
use async_trait::async_trait;
use serde_json::Value;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, oneshot, watch};
use Vine::Client;

use super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;

/// Bounded offline notification queue, flushed on sidecar connection.
mod Queue;

/// Maximum number of concurrent priority-scheduled requests per sidecar.
const MaxConcurrentSidecarRequests:usize = 8;

/// Maps a Vine error into the shared IPC error shape.
fn MapVineError(Error:impl std::fmt::Display) -> Error_Common::Enum {
	Error_Common::Enum::IPCError { Description:Error.to_string() }
}

/// Sends one plain request to `SideCarIdentifier`, mapping the transport error.
async fn SendRequestRaw(
	SideCarIdentifier:&str,

	Method:String,

	Parameters:Value,

	TimeoutMilliseconds:u64,
) -> Result<Value, Error_Common::Enum> {
	Client::SendRequest::Fn(
		SideCarIdentifier,
		Method,
		Parameters,
		TimeoutMilliseconds,
	)
	.await
	.map_err(|Error| MapVineError(Error))
}

/// Sends one cancellable request to `SideCarIdentifier`.
async fn SendRequestCancellableRaw(
	SideCarIdentifier:&str,

	Method:String,

	Parameters:Value,

	TimeoutMilliseconds:u64,

	CancelSignal:watch::Receiver<bool>,
) -> (Result<Value, Error_Common::Enum>, &'static str) {
	match Client::SendRequest::Cancellable::Fn(
		SideCarIdentifier,
		Method,
		Parameters,
		TimeoutMilliseconds,
		CancelSignal,
	)
	.await
	{
		Ok(Value) => (Ok(Value), "ok"),

		Err(Vine::Error::VineError::RequestCanceled { .. }) => {
			(
				Err(Error_Common::Enum::IPCError {
					Description:"request was cancelled by the caller".into(),
				}),
				"cancelled",
			)
		},

		Err(Error) => (Err(MapVineError(Error)), "error"),
	}
}

/// Emits the request span with the given outcome.
fn RecordRequestSpan(
	SideCarIdentifier:&str,

	Method:&str,

	Start:u64,

	Outcome:&str,
) {
	crate::otel_span!(
		"ipc.sidecar.request",
		Start,
		&[
			("sidecar", SideCarIdentifier),
			("method", Method),
			("outcome", Outcome),
		]
	);
}

/// Logs a slow-request warning when `ElapsedMilliseconds` is at least 250.
fn WarnIfSlow(
	SideCarIdentifier:&str,

	Method:&str,

	ElapsedMilliseconds:u64,
) {
	if ElapsedMilliseconds >= 250 {
		dev_log!(
			"ipc",
			"slow sidecar request '{}' on '{}' took {} ms",
			Method,
			SideCarIdentifier,
			ElapsedMilliseconds
		);
	}
}

/// One in-flight deduplicated request and its waiting callers.
struct DedupEntry {
	/// One-shot senders for every caller waiting on this request.
	Waiters:Vec<oneshot::Sender<Result<Value, Error_Common::Enum>>>,
}

/// Process-wide in-flight deduplication table.
static DedupRequests:OnceLock<Mutex<HashMap<String, DedupEntry>>> =
	OnceLock::new();

/// Returns the deduplication table, initialising it on first use.
fn DedupTable() -> &'static Mutex<HashMap<String, DedupEntry>> {
	DedupRequests.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Runs one deduplicated request and fans its result out to every waiter.
async fn SendRequestDeduplicated(
	SideCarIdentifier:String,

	Method:String,

	Parameters:Value,

	TimeoutMilliseconds:u64,

	DeduplicationKey:String,
) -> Result<Value, Error_Common::Enum> {
	let MapKey = format!(
		"{}\u{1f}{}\u{1f}{}",
		SideCarIdentifier, Method, DeduplicationKey
	);

	let MethodForError = Method.clone();

	let (Receiver, ShouldRun) = {
		let mut Guard = match DedupTable().lock() {
			Ok(Guard) => Guard,

			Err(Error) => Error.into_inner(),
		};

		if let Some(Entry) = Guard.get_mut(&MapKey) {
			let (Sender, Receiver) = oneshot::channel();

			Entry.Waiters.push(Sender);

			(Receiver, false)
		} else {
			let (Sender, Receiver) = oneshot::channel();

			Guard.insert(MapKey.clone(), DedupEntry { Waiters:vec![Sender] });

			(Receiver, true)
		}
	};

	if ShouldRun {
		let MapKeyForTask = MapKey.clone();

		let SideCarForTask = SideCarIdentifier.clone();

		tokio::spawn(async move {
			let Outcome = SendRequestRaw(
				&SideCarForTask,
				Method,
				Parameters,
				TimeoutMilliseconds,
			)
			.await;

			let Entry = {
				let mut Guard = match DedupTable().lock() {
					Ok(Guard) => Guard,

					Err(Error) => Error.into_inner(),
				};

				Guard.remove(&MapKeyForTask)
			};

			if let Some(Entry) = Entry {
				for Waiter in Entry.Waiters {
					let _ = Waiter.send(Outcome.clone());
				}
			}
		});
	}

	Receiver.await.unwrap_or_else(|_| {
		Err(Error_Common::Enum::IPCError {
			Description:format!(
				"deduplicated request '{}' to '{}' was dropped",
				MethodForError, SideCarIdentifier
			),
		})
	})
}

/// One caller waiting for a priority-scheduled sidecar slot.
struct PriorityWaiter {
	/// Lower numbers are served first.
	Priority:u8,

	/// Arrival order, used to break ties.
	Sequence:u64,

	/// Receives the owned permit when the dispatcher grants the slot.
	Grant:oneshot::Sender<OwnedSemaphorePermit>,
}

/// Per-sidecar priority queue and its concurrency permits.
struct PriorityState {
	/// Waiting callers.
	Queue:Vec<PriorityWaiter>,

	/// Whether a dispatcher task is already draining `Queue`.
	Dispatcher:bool,

	/// Concurrency permits shared by the dispatcher and the callers.
	Permits:Arc<Semaphore>,
}

/// Process-wide per-sidecar priority state.
static PriorityStates:OnceLock<Mutex<HashMap<String, PriorityState>>> =
	OnceLock::new();

/// Monotonic tie-breaking sequence for priority waiters.
static PrioritySequence:AtomicU64 = AtomicU64::new(1);

/// Returns the priority-state table, initialising it on first use.
fn PriorityTable() -> &'static Mutex<HashMap<String, PriorityState>> {
	PriorityStates.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Grants priority waiters for one sidecar an owned permit in priority order.
async fn RunPriorityDispatcher(SideCarIdentifier:String) {
	loop {
		let (Index, Permits) = {
			let mut Guard = match PriorityTable().lock() {
				Ok(Guard) => Guard,

				Err(Error) => Error.into_inner(),
			};

			let Some(State) = Guard.get_mut(&SideCarIdentifier) else {
				break;
			};

			if State.Queue.is_empty() {
				State.Dispatcher = false;

				break;
			}

			let Index = State
				.Queue
				.iter()
				.enumerate()
				.min_by_key(|(_, Waiter)| (Waiter.Priority, Waiter.Sequence))
				.map(|(Index, _)| Index)
				.unwrap_or(0);

			(Index, State.Permits.clone())
		};

		let Permit = match Permits.acquire_owned().await {
			Ok(Permit) => Permit,

			Err(_) => break,
		};

		let Waiter = {
			let mut Guard = match PriorityTable().lock() {
				Ok(Guard) => Guard,

				Err(Error) => Error.into_inner(),
			};

			match Guard.get_mut(&SideCarIdentifier) {
				Some(State) if Index < State.Queue.len() => {
					Some(State.Queue.remove(Index))
				},

				_ => None,
			}
		};

		match Waiter {
			Some(Waiter) => {
				let _ = Waiter.Grant.send(Permit);
			},

			None => {
				drop(Permit);
			},
		}
	}

	if let Ok(mut Guard) = PriorityTable().lock() {
		if let Some(State) = Guard.get_mut(&SideCarIdentifier) {
			State.Dispatcher = false;
		}
	}
}

/// Enqueues one waiter and awaits its granted permit.
async fn AcquirePrioritySlot(
	SideCarIdentifier:&str,

	Priority:u8,
) -> Result<OwnedSemaphorePermit, Error_Common::Enum> {
	let (Sender, Receiver) = oneshot::channel();

	let Sequence = PrioritySequence.fetch_add(1, Ordering::Relaxed);

	let ShouldSpawn = {
		let mut Guard = match PriorityTable().lock() {
			Ok(Guard) => Guard,

			Err(Error) => Error.into_inner(),
		};

		let State = Guard
			.entry(SideCarIdentifier.to_string())
			.or_insert_with(|| PriorityState {
				Dispatcher:false,

				Permits:Arc::new(Semaphore::new(
					MaxConcurrentSidecarRequests,
				)),

				Queue:Vec::new(),
			});

		State.Queue.push(PriorityWaiter {
			Grant:Sender,

			Priority,

			Sequence,
		});

		if State.Dispatcher {
			false
		} else {
			State.Dispatcher = true;

			true
		}
	};

	if ShouldSpawn {
		tokio::spawn(RunPriorityDispatcher(SideCarIdentifier.to_string()));
	}

	Receiver.await.map_err(|_| Error_Common::Enum::IPCError {
		Description:format!(
			"priority dispatcher for '{}' stopped before granting a slot",
			SideCarIdentifier
		),
	})
}

/// Acquires a priority slot, runs the request and releases the slot on every
/// exit path.
async fn SendRequestWithPriority(
	SideCarIdentifier:&str,

	Method:String,

	Parameters:Value,

	TimeoutMilliseconds:u64,

	Priority:u8,
) -> Result<Value, Error_Common::Enum> {
	let Permit = AcquirePrioritySlot(SideCarIdentifier, Priority).await?;

	let Outcome = SendRequestRaw(
		SideCarIdentifier,
		Method,
		Parameters,
		TimeoutMilliseconds,
	)
	.await;

	drop(Permit);

	Outcome
}

#[async_trait]
impl IPC::Provider::Trait for MountainEnvironment {
	/// Sends a fire-and-forget notification to a specified sidecar.
	async fn SendNotificationToSideCar(
		&self,

		SideCarIdentifier:String,

		Method:String,

		Parameters:Value,
	) -> Result<(), Error_Common::Enum> {
		let Start = crate::IPC::DevLog::NowNano::Fn();

		let (Outcome, Answer) =
			match Client::IsClientConnected::Fn(&SideCarIdentifier) {
				true => {
					match Client::SendNotification::Fn(
						SideCarIdentifier.clone(),
						Method.clone(),
						Parameters,
					)
					.await
					{
						Ok(()) => ("sent", Ok(())),

						Err(Error) => {
							(
								"error",
								Err(Error_Common::Enum::IPCError {
									Description:Error.to_string(),
								}),
							)
						},
					}
				},

				false => {
					let Depth = Queue::Enqueue(
						&SideCarIdentifier,
						Method.clone(),
						Parameters,
					);

					dev_log!(
						"ipc",
						"sidecar '{}' not connected; queued notification \
						 (depth {})",
						SideCarIdentifier,
						Depth
					);

					("queued", Ok(()))
				},
			};

		crate::otel_span!(
			"ipc.sidecar.notify",
			Start,
			&[
				("sidecar", SideCarIdentifier.as_str()),
				("method", Method.as_str()),
				("outcome", Outcome),
			]
		);

		Answer
	}

	/// Sends an ordered batch of notifications to one sidecar.
	async fn SendNotificationBatchToSideCar(
		&self,

		SideCarIdentifier:String,

		Notifications:Vec<(String, Value)>,
	) -> Result<(), Error_Common::Enum> {
		let Start = crate::IPC::DevLog::NowNano::Fn();

		let Answer = match Client::IsClientConnected::Fn(&SideCarIdentifier) {
			true => {
				let mut Failure = None;

				for (Method, Parameters) in Notifications {
					if let Err(Error) = Client::SendNotification::Fn(
						SideCarIdentifier.clone(),
						Method,
						Parameters,
					)
					.await
					{
						Failure = Some(Error_Common::Enum::IPCError {
							Description:Error.to_string(),
						});

						break;
					}
				}

				match Failure {
					Some(Error) => Err(Error),

					None => Ok(()),
				}
			},

			false => {
				let Depth =
					Queue::EnqueueBatch(&SideCarIdentifier, Notifications);

				dev_log!(
					"ipc",
					"sidecar '{}' not connected; queued notification batch \
					 (depth {})",
					SideCarIdentifier,
					Depth
				);

				Ok(())
			},
		};

		let Outcome = match &Answer {
			Ok(_) => "sent",

			Err(_) => "error",
		};

		crate::otel_span!(
			"ipc.sidecar.notify.batch",
			Start,
			&[
				("sidecar", SideCarIdentifier.as_str()),
				("outcome", Outcome),
			]
		);

		Answer
	}

	/// Sends a request to a specified sidecar and awaits a response.
	async fn SendRequestToSideCar(
		&self,

		SideCarIdentifier:String,

		Method:String,

		Parameters:Value,

		TimeoutMilliseconds:u64,
	) -> Result<Value, Error_Common::Enum> {
		let Start = crate::IPC::DevLog::NowNano::Fn();

		let Answer = SendRequestRaw(
			&SideCarIdentifier,
			Method.clone(),
			Parameters,
			TimeoutMilliseconds,
		)
		.await;

		let ElapsedMilliseconds =
			crate::IPC::DevLog::NowNano::Fn().saturating_sub(Start) / 1_000_000;

		let Outcome = match &Answer {
			Ok(_) => "ok",

			Err(_) => "error",
		};

		RecordRequestSpan(&SideCarIdentifier, &Method, Start, Outcome);

		WarnIfSlow(&SideCarIdentifier, &Method, ElapsedMilliseconds);

		Answer
	}

	/// Sends a request that can be cancelled through `CancelSignal`.
	async fn SendRequestToSideCarCancellable(
		&self,

		SideCarIdentifier:String,

		Method:String,

		Parameters:Value,

		TimeoutMilliseconds:u64,

		CancelSignal:watch::Receiver<bool>,
	) -> Result<Value, Error_Common::Enum> {
		let Start = crate::IPC::DevLog::NowNano::Fn();

		let (Answer, Outcome) = SendRequestCancellableRaw(
			&SideCarIdentifier,
			Method.clone(),
			Parameters,
			TimeoutMilliseconds,
			CancelSignal,
		)
		.await;

		let ElapsedMilliseconds =
			crate::IPC::DevLog::NowNano::Fn().saturating_sub(Start) / 1_000_000;

		RecordRequestSpan(&SideCarIdentifier, &Method, Start, Outcome);

		WarnIfSlow(&SideCarIdentifier, &Method, ElapsedMilliseconds);

		Answer
	}

	/// Sends a request through the per-sidecar priority dispatcher.
	async fn SendRequestToSideCarWithPriority(
		&self,

		SideCarIdentifier:String,

		Method:String,

		Parameters:Value,

		TimeoutMilliseconds:u64,

		Priority:u8,
	) -> Result<Value, Error_Common::Enum> {
		let Start = crate::IPC::DevLog::NowNano::Fn();

		let Answer = SendRequestWithPriority(
			&SideCarIdentifier,
			Method.clone(),
			Parameters,
			TimeoutMilliseconds,
			Priority,
		)
		.await;

		let ElapsedMilliseconds =
			crate::IPC::DevLog::NowNano::Fn().saturating_sub(Start) / 1_000_000;

		let Outcome = match &Answer {
			Ok(_) => "ok",

			Err(_) => "error",
		};

		RecordRequestSpan(&SideCarIdentifier, &Method, Start, Outcome);

		WarnIfSlow(&SideCarIdentifier, &Method, ElapsedMilliseconds);

		Answer
	}

	/// Sends a request coalesced with identical in-flight requests.
	async fn SendRequestToSideCarDeduplicated(
		&self,

		SideCarIdentifier:String,

		Method:String,

		Parameters:Value,

		TimeoutMilliseconds:u64,

		DeduplicationKey:String,
	) -> Result<Value, Error_Common::Enum> {
		let Start = crate::IPC::DevLog::NowNano::Fn();

		let Answer = SendRequestDeduplicated(
			SideCarIdentifier.clone(),
			Method.clone(),
			Parameters,
			TimeoutMilliseconds,
			DeduplicationKey,
		)
		.await;

		let ElapsedMilliseconds =
			crate::IPC::DevLog::NowNano::Fn().saturating_sub(Start) / 1_000_000;

		let Outcome = match &Answer {
			Ok(_) => "ok",

			Err(_) => "error",
		};

		RecordRequestSpan(&SideCarIdentifier, &Method, Start, Outcome);

		WarnIfSlow(&SideCarIdentifier, &Method, ElapsedMilliseconds);

		Answer
	}
}
