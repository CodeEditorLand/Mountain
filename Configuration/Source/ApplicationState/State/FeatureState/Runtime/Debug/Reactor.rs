//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor: typed debug reactors
//!
//! ## Contract
//!
//! - `SessionCommand::SessionCommand` / `SessionReactor::SessionReactor` /
//!   `SessionHandle::Handle`: one typed `Reactor::Actor::Reactor` owns the
//!   active debug sessions, ext-host adapter handles, breakpoints, focused
//!   session id, focused stack item and per-session console buffers after
//!   start. Every mutation publishes a new immutable `Arc<SessionSnapshot>`
//!   through `Reactor::Latest` before replying; getters borrow that snapshot
//!   synchronously with no mutex.
//! - `RegistryCommand::RegistryCommand` / `RegistryReactor::RegistryReactor` /
//!   `RegistryHandle::Handle`: one typed reactor owns the configuration
//!   provider registrations (latest per type and ordered per-type lists),
//!   adapter descriptor factory registrations and the provided/resolved
//!   configuration caches. It publishes immutable `Arc<RegistrySnapshot>`
//!   snapshots before replying.
//! - `PendingCommand::PendingCommand` / `PendingReactor::PendingReactor` /
//!   `PendingHandle::Handle`: one typed reactor solely owns the pending DAP
//!   request senders keyed by `seq` and the monotonic DAP sequence counter.
//!   `Register` moves a sender into the actor, `Resolve` removes and sends the
//!   response, `Cancel` removes and drops the sender, and `NextSequence`
//!   allocates the next sequence. The snapshot exposes only pending ids and the
//!   next sequence, never a sender.
//! - Every handle's `new()` builds an empty immutable snapshot without spawning
//!   a task, so `DebugState::default()` is valid outside a Tokio runtime. Each
//!   actor starts lazily once, on the first async write, through a shared
//!   `tokio::sync::OnceCell`.
//! - The three groups are independent: no command touches state owned by
//!   another reactor, so each cross-field invariant (for example registering a
//!   session, focusing it and clearing the stack item) is applied atomically by
//!   one actor.
//!
//! ## Limits
//!
//! - At most three actor tasks per `DebugState`; dropping every handle closes
//!   the matching mailbox and ends that task.
//! - Session and registry snapshots are whole-value immutable copies: a write
//!   clones the affected actor's maps before publishing, so readers never
//!   observe a partially applied mutation. Pending snapshots hold ids only.
//! - Dropping every handle closes the pending mailbox and drops any senders
//!   still waiting in the actor, so their receivers observe a closed channel.

pub mod PendingCommand;

pub mod PendingHandle;

pub mod PendingReactor;

pub mod PendingSnapshot;

pub mod RegistryCommand;

pub mod RegistryHandle;

pub mod RegistryReactor;

pub mod RegistrySnapshot;

pub mod SessionCommand;

pub mod SessionHandle;

pub mod SessionReactor;

pub mod SessionSnapshot;

#[cfg(test)]
mod Test;
