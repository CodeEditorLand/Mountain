//! # LibraryMountain::ApplicationState::State::FeatureState::State::SCMHandleCounter: source-control provider handle counter
//!
//! ## Contract
//!
//! - `Snapshot::Snapshot`: immutable view holding the next source-control
//!   provider handle counter (starts at 1).
//! - `Command::Command`: the typed `NextHandle` write.
//! - `Reactor::SCMHandleCounterReactor`: typed `Reactor::Actor::Reactor` that
//!   solely owns the counter after start, publishes a new immutable snapshot
//!   and then replies with the pre-increment value.
//! - `Handle::Handle`: cheaply cloneable handle exposing synchronous snapshot
//!   reads (`Read`, `Snapshot`, `Current`) and the asynchronous `NextHandle`
//!   write.
//! - `MUST` start the counter at 1 in `Handle::new`.
//! - `Default` never spawns a task: the handle starts with the counter at 1 and
//!   lazily starts its actor on the first async write.
//!
//! ## Limits
//!
//! - In-memory only; values are unique per process and wrap with
//!   `wrapping_add(1)` after `u32::MAX`.
//! - Only compiled with `ReactorDiagnostics`; the default mode keeps the
//!   `Arc<AtomicU32>` field.

pub mod Command;

pub mod Snapshot;

pub mod Handle;

pub mod Reactor;

#[cfg(test)]
mod Test;
