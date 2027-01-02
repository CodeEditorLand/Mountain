//! # LibraryMountain::ApplicationState::State::FeatureState::State::SearchReactor: in-flight search auxiliary state
//!
//! ## Contract
//!
//! - `Snapshot::Snapshot`: immutable view of the active search abort handles,
//!   the cooperative cancellation flags and the search-ID counter.
//! - `Command::Command`: typed writes accepted by the search reactor. `NextID`
//!   mints the next search id, `RegisterFlag` publishes a cooperative
//!   cancellation flag, `RegisterActive` records a task abort handle, `Finish`
//!   removes both entries for a finished search and `Cancel` flips the flag,
//!   removes and aborts the active task handle.
//! - `Reactor::SearchReactor`: typed `Reactor::Actor::Reactor` that solely owns
//!   the search auxiliary state after start, publishes a new immutable snapshot
//!   after every write and then replies.
//! - `Handle::Handle`: cheaply cloneable handle exposing synchronous snapshot
//!   reads (`Read`, `Snapshot`, `CancellationFlag`, `HasActive`,
//!   `CurrentSearchID`) and asynchronous typed writes (`NextID`,
//!   `RegisterFlag`, `RegisterActive`, `Finish`, `Cancel`).
//! - `MUST` start `SearchIDCounter` at 1 in `Handle::new`.
//! - `Default` never spawns a task: the handle starts with an empty snapshot
//!   and lazily starts its actor on the first async write.
//!
//! ## Limits
//!
//! - In-memory only; entries exist while a search is in flight.
//! - The cancellation handles are `Hosted::Time::Scope::Scope` (the shared
//!   `Hosted::Time::Scope::Scope` type) shared with the synchronous ripgrep walkers;
//!   the actor owns the map, the walkers poll the scope handle they read from
//!   the snapshot.
//! - Only compiled with `ReactorSearch`; the default mode keeps the three raw
//!   fields on `FeatureState::State::FeatureStateStateRow`.

pub mod CancelOutcome;

pub mod Command;

pub mod Snapshot;

pub mod Handle;

pub mod Reactor;

#[cfg(test)]
mod Test;
