//! # LibraryMountain::ApplicationState::State::UIState::Reactor: pending-request reactor
//!
//! ## Contract
//!
//! - `Command::Command`: typed commands accepted by the UIState reactor: `Add {
//!   id, sender, reply }`, `Remove { id, reply }` and `ClearAll { reply }`.
//! - `UIStateReactor::UIStateReactor`: typed `Reactor::Actor::Reactor` that
//!   solely owns the pending request map (and therefore every oneshot sender)
//!   after start.
//! - `Handle::Handle`: cheaply cloneable handle. `Count`, `Contains` and
//!   `GetPendingRequests` borrow the latest immutable `Arc<BBTreeSet<String>>`
//!   snapshot of pending ids from `Reactor::Latest` with no mutex; the async
//!   writers send typed commands to the owning actor.
//! - `Handle::Handle::new` constructs an empty snapshot without spawning a
//!   task, so it is valid outside a Tokio runtime. The actor starts lazily
//!   once, on the first async write, through a shared `tokio::sync::OnceCell`.
//! - The actor publishes a new id snapshot before replying, so a writer that
//!   awaits its reply can immediately observe the change through the
//!   synchronous queries.
//!
//! ## Limits
//!
//! - One actor task at most; dropping every handle closes the mailbox and ends
//!   the task, dropping any senders still pending in the actor.
//! - Snapshots hold ids only: senders never leave the actor except through a
//!   `Remove` reply.

pub mod Command;

pub mod Handle;

pub mod UIStateReactor;

#[cfg(test)]
mod Test;
