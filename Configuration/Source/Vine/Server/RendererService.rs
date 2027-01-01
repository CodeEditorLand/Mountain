//! # LibraryMountain::Vine::Server::RendererService: generic renderer gRPC surface
//!
//! ## Contract
//!
//! - `Service::RendererService::ServiceRendererService` implements the
//!   `Vine::Generated::renderer_service_server::RendererService` trait: `call`,
//!   `notify`, `cancel`, `open_stream` and `watch`, reusing the generic
//!   `GenericRequest` / `GenericResponse` / `GenericNotification` /
//!   `CancelOperationRequest` / `Envelope` messages.
//! - `Service::RendererService::ServiceRendererService::Create(<AppHandle>) -> Self` builds the
//!   service around one
//!   `Transport::RendererAdapter::Transport::gRPCRendererTransport::TransportgRPCRendererTransport`
//!   (dispatch handle plus emitter) and one per-connection registry keyed by
//!   `ChannelID`: connection `0` is the unary connection used by `call` /
//!   `notify` / `cancel`; `open_stream` and `watch` each allocate a fresh
//!   `ChannelID` with its own `ActiveOperations` map, outbound `Envelope`
//!   sender and (for `watch`) channel filter. There is no second
//!   active-operation map and no second channel registry.
//! - `call` and every `Request` frame on `open_stream` run through the single
//!   `Transport::RendererAdapter::Operations::DispatchRendererMethod::Fn` seam;
//!   `notify` and `Notification` frames run through the same seam as
//!   fire-and-forget requests. `open_stream` answers with `Envelope` `Response`
//!   frames carrying the request id and the connection `ChannelID`.
//! - `watch` opens a server-streaming event subscription: the notification
//!   `Method` is the channel filter (empty or `*` matches every channel,
//!   `prefix*` is a prefix match, anything else is an exact match) and matching
//!   Mountain emits arrive as `Envelope` `Notification` frames.
//! - Mountain emits reach attached streams through
//!   `Transport::RendererAdapter::Operations::Emit::Fn`: the first attached
//!   stream attaches the service's emitter to the shared
//!   `Transport::gRPCRendererTransport::TransportgRPCRendererTransport` and
//!   installs it in the renderer port; the last detached stream detaches it and
//!   restores `Transport::TauriRendererTransport::TransportTauriRendererTransport`.
//!   While no stream is attached
//!   `Transport::gRPCRendererTransport::TransportgRPCRendererTransport::Emit`
//!   refuses, so the Tauri emit path is unchanged.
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
//! - Under `ReactorSessions` the `open_stream` read pump uses the bounded
//!   concurrent `Session::Controller`: request and notification tasks run
//!   independently under a per-connection semaphore and `Cancel` fires the
//!   matching session token inline. Without the feature the pump stays
//!   sequential.
//!
//! ## Limits
//!
//! - Unary `call` / `notify` / `cancel` carry no transport connection identity,
//!   so they share connection `0`; a `cancel` RPC reaches only connection `0`
//!   (cancel an `open_stream` request with the stream's `Cancel` frame).
//! - By default a request frame on `open_stream` is dispatched sequentially by
//!   the read pump; concurrent renderer requests use the unary `call` RPC or
//!   separate streams. `ReactorSessions` switches the stream pump to the
//!   bounded concurrent `Session::Controller` (at most
//!   `Session::Limits::MaxConcurrent` executing tasks and
//!   `Session::Limits::MaxAdmitted` admitted requests per stream).
//! - A slow or full stream drops the frame (`try_send`) instead of applying
//!   backpressure; the emit returns an error when no stream accepts it.
//! - The renderer port is process-wide
//!   (`Transport::RendererAdapter::Operations::Install::Fn`); while a renderer
//!   stream is attached every `EmitOn::Fn` site routes to it, and the transport
//!   restored on the last detach is the Tauri transport.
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
//!   `MountainService` and `CocoonService`; the `VinegRPC`/`VinegRPCWeb` routes
//!   select the renderer gRPC client that calls it.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Contract;

pub mod Protocol;

pub mod Service;

/// Bounded concurrent renderer stream sessions (`ReactorSessions`).
#[cfg(feature = "ReactorSessions")]
pub mod Session;

#[cfg(test)]
mod Tests;
