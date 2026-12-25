//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Reactor: typed output channels reactor
//!
//! ## Contract
//!
//! - `Command::Command`: the typed write commands accepted by the output
//!   channels actor. Map commands (`AddOrUpdate`, `AddIfAbsent`, `Remove`,
//!   `Clear`) replace or drop whole channel rows; channel commands (`Register`,
//!   `RecordAppend`, `AppendContent`, `ReplaceContent`, `ClearContent`,
//!   `SetVisibility`, `Reveal`) mutate one existing or inserted row. Every
//!   command carries a one-shot reply that completes after the new snapshot has
//!   been published.
//! - `OutputChannelsReactor::OutputChannelsReactor`: typed
//!   `Reactor::Actor::Reactor` that solely owns the channel table after start.
//!   Its initial table is the snapshot supplied at spawn time; it never reads
//!   or writes another aggregate.
//! - `Handle::Handle`: cheaply cloneable handle. Reads borrow the latest
//!   immutable `Arc<Snapshot>` from `Reactor::Latest` with no mutex; writes are
//!   typed commands sent to the owning actor.
//! - `Handle::Handle::new` constructs the initial empty snapshot without
//!   spawning a task, so it is valid outside a Tokio runtime. The actor is
//!   started lazily once, on the first async write, through a shared
//!   `tokio::sync::OnceCell`.
//! - `Handle::Handle` serializes writes issued through one handle (and its
//!   clones) with an async ordering gate, then awaits the actor's reply. Reads
//!   never take the gate.
//!
//! ## Limits
//!
//! - The aggregate owns at most one actor task; dropping every handle closes
//!   the mailbox and ends that task.
//! - Snapshots are immutable maps of `Arc<OutputChannelStateDTO>` values: a
//!   write publishes a new map that shares every unchanged channel with the
//!   previous snapshot. The touched channel's DTO is cloned once per write so
//!   readers never observe a partially mutated channel.

pub mod Command;

pub mod Handle;

pub mod OutputChannelsReactor;

pub mod Snapshot;

#[cfg(test)]
mod Test;
