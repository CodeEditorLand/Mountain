//! # LibraryMountain::Vine::Server::RendererService::Session: bounded concurrent renderer sessions
//!
//! ## Contract
//!
//! - `Admission::SessionAdmissionRow`: pure per-connection admission and
//!   cancellation table. It bounds the number of admitted requests, keys each
//!   entry by the wire `RequestIdentifier`, owns one `CancellationToken` per
//!   admitted request, refuses duplicate ids, overflow and closed sessions,
//!   fires a known token on `Cancel`, releases an entry on `Complete` and fires
//!   every token while emptying the table on `Close`.
//! - `Controller::SessionController` / `Controller::Run`: feature-on read pump
//!   for one `open_stream` connection. It keeps reading `Envelope` frames while
//!   admitted request and notification tasks run concurrently on the current
//!   Tokio runtime, bounded by a `tokio::sync::Semaphore`. Request tasks own
//!   their response send through the connection's bounded outbound sender;
//!   `Cancel` frames are handled inline and immediately fire the matching
//!   session token; stream end cancels every token, aborts and joins all tasks
//!   and closes the connection.
//!
//! ## Limits
//!
//! - Only compiled under `ReactorSessions`; without the feature the sequential
//!   `Service::SpawnRendererReadPump::Fn` body runs unchanged.
//! - Cancellation drops the in-flight dispatch future at the `select!`;
//!   cooperative cancel verbs are not invoked.
//! - The controller is a typed Tokio task-set state machine rather than a
//!   `Reactor::Actor::Reactor`: request tasks must await bounded outbound
//!   channel capacity, while a reactor's synchronous `handle`/`Outbox` sink
//!   cannot await.

/// Pure bounded admission and cancellation table for one renderer session.
pub mod Admission;

/// Per-connection concurrent session controller and pump loop.
pub mod Controller;

/// Session concurrency and admission limits.
pub mod Limits;

#[cfg(all(test, feature = "ReactorSessions"))]
mod Test;
