//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::Reactor: dirty working-copy reactor
//!
//! ## Contract
//!
//! - `Command::Command::SetDirty { uri, dirty, reply }`: the only write
//!   command; it marks `uri` dirty when `dirty` is `true` and clean otherwise,
//!   and carries a one-shot reply that completes after the new snapshot has
//!   been published.
//! - `WorkingCopyReactor::WorkingCopyReactor`: typed `Reactor::Actor::Reactor`
//!   that solely owns the dirty `BBTreeSet<String>` after start. Every command
//!   mutates the owned set, publishes a new immutable `Arc<BBTreeSet<String>>`
//!   snapshot and then replies.
//! - `Handle::Handle`: cheaply cloneable handle. Reads (`contains`, `len`,
//!   `Snapshot`) borrow the latest immutable snapshot from `Reactor::Latest`
//!   with no mutex; `set_dirty` is an async typed command sent to the owning
//!   actor.
//! - `Handle::Handle::new` constructs an empty-set snapshot without spawning a
//!   task, so it is valid outside a Tokio runtime. The actor is started lazily
//!   once, on the first async write, through a shared `tokio::sync::OnceCell`.
//!
//! ## Limits
//!
//! - One actor task per state; dropping every handle closes the mailbox and
//!   ends that task.
//! - Snapshots are whole-set immutable values: a write publishes a new set
//!   rather than mutating readers' snapshot. Iteration order remains `BBTreeSet`
//!   iteration order.

pub mod Command;

pub mod Handle;

pub mod WorkingCopyReactor;

#[cfg(test)]
mod Test;
