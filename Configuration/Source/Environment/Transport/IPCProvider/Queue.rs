//! # LibraryMountain::Environment::Transport::IPCProvider::Queue: offline notification queue
//!
//! ## Contract
//!
//! - `Enqueue(<SideCarIdentifier>, <Method>, <Parameters>) -> usize`: parks the
//!   `(Method, Parameters)` pair for a sidecar, dropping the oldest entry past
//!   64 per sidecar, and starts one flusher task per sidecar.
//! - `EnqueueBatch(<SideCarIdentifier>, <Notifications>) -> usize`: parks an
//!   ordered batch under one admission, dropping the oldest entries past 64 per
//!   sidecar, and starts one flusher task per sidecar.
//! - `MUST` await `Vine::Client::Connection::WaitForClientConnection` with a 10
//!   s budget and then send every queued notification in order via
//!   `Vine::Client::Dispatch::SendNotification`.
//! - Refuses queues over 64 entries per sidecar (mechanism: `if` + `pop_front`,
//!   drop logged) and a sidecar that does not connect within 10 s (mechanism:
//!   `DropQueue`, drop count logged).
//!
//! ## Limits
//!
//! - `Enqueue` returns `0` when the queue mutex is poisoned.
//! - A failed flush send is logged and the item is not retried.
//!
//! Because: startup notifications would otherwise be lost before Cocoon's
//! handshake completes.
//!
//! Cohesive mechanism: Enqueue, PopFront, DropQueue and Flush share the
//! process-wide queue map and its single-flusher invariant.

pub mod Drain;

pub mod Operations;

pub mod State;
