//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::Reactor: diagnostics reactor
//!
//! ## Contract
//!
//! - `Command::Command`: typed writes accepted by the diagnostics reactor:
//!   `SetByOwner`, `SetByOwnerAndResource`, `ClearByOwner`,
//!   `ClearByOwnerAndResource` and `ClearAll`.
//! - `DiagnosticsReactor::DiagnosticsReactor`: typed `Reactor::Actor::Reactor`
//!   that solely owns the owner -> resource -> markers map after start. Every
//!   command mutates the owned map, publishes a new immutable snapshot and then
//!   replies.
//! - `Handle::Handle`: cheaply cloneable handle. Reads borrow the latest
//!   immutable `Arc<Snapshot::ReactorSnapshotTypeType>` from `Reactor::Latest`
//!   with no mutex; writes are async typed commands sent through an ordering
//!   gate to the owning actor.
//! - `Handle::Handle::new` constructs an empty snapshot without spawning a
//!   task, so it is valid outside a Tokio runtime. The actor starts lazily
//!   once, on the first async write, through a shared `tokio::sync::OnceCell`.
//!
//! ## Limits
//!
//! - One actor task per state; dropping every handle closes the mailbox and
//!   ends that task.
//! - Marker lists are `Arc`-shared: a write clones only the touched resource
//!   list and publishes a new snapshot over shared owner/resource maps.

pub mod Command;

pub mod DiagnosticsReactor;

pub mod Handle;

pub mod Snapshot;

#[cfg(test)]
mod Test;
