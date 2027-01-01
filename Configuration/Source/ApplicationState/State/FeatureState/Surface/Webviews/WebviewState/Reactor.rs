//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Reactor: typed webviews reactor
//!
//! ## Contract
//!
//! - `Command::Command`: the typed write commands accepted by the webviews
//!   actor. Active-panel commands (`AddOrUpdate`, `Remove`, `Clear`,
//!   `MarkReady`, `SetHTML`, `SetTitle`, `SetVisible`), registration commands
//!   (`RegisterViewProvider`, `UnregisterViewProvider`, `RegisterSerializer`,
//!   `UnregisterSerializer`) and runtime commands (`SetRuntime`,
//!   `RemoveRuntime`, `UpdateRuntime`, `MigrateRuntime`) mirror the methods of
//!   the same name on `WebviewState::WebviewsWebviewState`. Every command
//!   carries a one-shot reply that completes after the new snapshot has been
//!   published (or after an absent-id no-op).
//! - `WebviewsReactor::WebviewsReactor`: typed `Reactor::Actor::Reactor` that
//!   solely owns the `ActiveWebviews`, `ViewProviders`, `Serializers` and
//!   `Runtime` tables after start. Its initial tables are the snapshot supplied
//!   at spawn time; it never reads or writes another aggregate.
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
//! - Snapshots are immutable ordered maps of `Arc`-shared values: a write
//!   publishes a new snapshot that shares every unchanged entry with the
//!   previous snapshot. The touched entry is cloned once per write so readers
//!   never observe a partially mutated DTO.
//! - `UpdateRuntime` closures run inside the actor and must be `Send +
//!   'static`; they must not block or await.

pub mod Command;

pub mod Handle;

pub mod Snapshot;

pub mod WebviewsReactor;

#[cfg(test)]
mod Test;
