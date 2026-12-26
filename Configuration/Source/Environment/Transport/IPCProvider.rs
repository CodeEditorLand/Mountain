//! # LibraryMountain::Environment::Transport::IPCProvider: IPC provider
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
//!   `Client::Dispatch::SendRequest::Cancellable::Fn`, so flipping the signal
//!   cancels the in-flight RPC and returns `IPCError`; a cancelled call records
//!   the `cancelled` outcome.
//! - `SendRequestToSideCarWithPriority` admits requests through a per-sidecar
//!   priority dispatcher: lower `Priority` values are granted the next slot
//!   first, at most `MaxConcurrentSidecarRequests` requests run at once, and
//!   the slot is held until the request completes.
//! - `SendRequestToSideCarDeduplicated` coalesces identical in-flight
//!   `(sidecar, method, DeduplicationKey)` calls onto one Vine request and fans
//!   the cloned result out to every waiter; the entry is removed when the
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
//!   (`Client::Dispatch::SendRequest` / `Client::Dispatch::SendNotification`
//!   prefer it under `LAND_VINE_STREAMING=1`); the `IPC::Provider::Trait`
//!   contract exposes only notification and request/reply, so this layer does
//!   not expose payload-chunk streaming or sidecar-to-main requests.
//!   Sidecar-to-main requests already flow through `Vine::Server` and the
//!   request handler installed by `MountainVinegRPCService`; adding
//!   provider-level streaming needs a Vine proto/trait extension.
//! - Notification delivery is best effort: queued notifications are dropped
//!   when the queue overflows or the sidecar does not connect in time.
//! - Batching is provider-level queue admission only; Vine's transport has no
//!   batch-notification frame, so a connected sidecar receives the entries as
//!   individual notifications in order.
//! - Priority controls admission order only; it does not preempt a request that
//!   is already in flight, and the queue wait is not counted against
//!   `TimeoutMilliseconds`.
//! - Deduplication coalesces only in-flight calls with an explicit key; a call
//!   after the first one settles starts a new request.
//! - Unix domain sockets are not supported: Vine's client/server endpoints are
//!   `host:port` TCP (`Client::Endpoint` and `Server::ValidateSocketAddress`
//!   parse `SocketAddr`), so a Unix-socket transport needs a Vine proto/client
//!   change.
//! - A priority waiter whose dispatcher task exits abnormally receives
//!   `IPCError`; the dispatcher is restarted on the next request.

/// Bounded offline notification queue, flushed on sidecar connection.
mod Queue;

pub mod Contract;

#[cfg(feature = "ReactorBestEffort")]
pub mod ReactorBestEffort;

pub mod Requests;

pub mod State;

pub mod Types;
