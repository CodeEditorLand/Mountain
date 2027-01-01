//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::Reactor: typed tree views reactor
//!
//! ## Contract
//!
//! - `Command::Command`: the typed write commands accepted by the tree views
//!   actor. `AddOrUpdate`, `Remove`, `Clear` and `SetVisible` mirror the
//!   methods of the same name on `TreeViews::SurfaceTreeViews`; `Update`
//!   carries a caller-supplied mutation that mirrors `BBTreeMap::update` (runs
//!   only on an existing entry). Every command carries a one-shot reply that
//!   completes after the new snapshot has been published.
//! - `TreeViewsReactor::TreeViewsReactor`: typed `Reactor::Actor::Reactor` that
//!   solely owns the active tree views table after start. Its initial table is
//!   the snapshot supplied at spawn time; it never reads or writes another
//!   aggregate.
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
//! - Snapshots are immutable ordered maps of `Arc<TreeViewStateDTO>` values: a
//!   write publishes a new map that shares every unchanged tree view with the
//!   previous snapshot. The touched view's DTO is cloned once per write so
//!   readers never observe a partially mutated view.
//! - `Update` closures run inside the actor and must be `Send + 'static`; they
//!   must not block or await.

pub mod Command;

pub mod Handle;

pub mod Snapshot;

pub mod TreeViewsReactor;

#[cfg(test)]
mod Test;
