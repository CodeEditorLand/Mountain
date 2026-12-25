//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::UiState: UI-state reactor
//!
//! ## Contract
//!
//! - `Command::Command`: typed UI-state command `UpdateUIState`, carrying the
//!   complete replacement `UIStateSynchronization`.
//! - `UiStateReactor::UiStateReactor`: typed `Reactor::Actor::Reactor` that
//!   solely owns the UI-state aggregate after start and publishes a new
//!   immutable snapshot before replying.
//! - `Handle::Handle`: cheaply cloneable handle. Reads borrow the latest
//!   immutable `Arc<UIStateSynchronization>` snapshot from `Reactor::Latest`;
//!   writes are sent to the owning actor and awaited.
//! - `Handle::Handle::new` builds the default UI state (theme `"default"`, a
//!   1x1 grid of 100x100 cells, zoom `1.0`, sidebar/panel/status bar visible)
//!   without spawning a task, so it is safe outside a Tokio runtime.
//!
//! ## Limits
//!
//! - At most one actor task per handle; dropping every handle closes the
//!   mailbox and ends the task.
//! - Snapshots are whole-aggregate immutable values; a write publishes a new
//!   `Arc<UIStateSynchronization>` rather than mutating readers' snapshots.

pub mod Command;

pub mod UiStateReactor;

pub mod Handle;
