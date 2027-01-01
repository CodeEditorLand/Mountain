//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState: NavigationHistoryState
//!
//! ## Contract
//!
//! - Default (`not(feature = "ReactorNavigation")`): the stack and its cursor
//!   live behind one `Arc<Mutex<History>>`; every reader and writer is
//!   synchronous.
//! - `ReactorNavigation`: the whole aggregate (stack and cursor) is owned by
//!   one typed `Reactor::NavigationHistoryReactor::NavigationHistoryReactor`,
//!   reached through a cheaply cloneable `Reactor::Handle::Handle`. There is no
//!   `Arc<Mutex<History>>` in this path. Reads stay synchronous and borrow the
//!   latest immutable `Arc<Reactor::Snapshot::ReactorSnapshotRowType>` published to
//!   `Reactor::Latest` with no lock; writes are typed commands sent to the
//!   owning actor, which mutates its owned aggregate, publishes a new snapshot
//!   and then replies. `Default` never spawns a task: the actor starts lazily
//!   on the first async write, so `NavigationHistoryState::default()` is valid
//!   outside a Tokio runtime.
//!
//! ## Reactor-mode signature changes
//!
//! - Under `ReactorNavigation` the writers `Push`, `GoBack`, `GoForward` and
//!   `Clear` are `async fn`: each awaits its actor reply sent after the new
//!   snapshot is published. Their default-mode signatures and bodies are
//!   unchanged.
//! - All readers (`CanGoBack`, `CanGoForward`, `GetStack`) keep their
//!   synchronous signatures in both modes.
//!
//! ## Limits
//!
//! - Reactor mode starts at most one Tokio task, on the first async write; a
//!   state that is only read never starts a task.

/// Tracks the editor navigation history stack (back/forward).
/// Implements a cursor-based navigation stack where `Index` points to the
/// current position. GoBack decrements the index; GoForward increments it.
/// Pushing a new entry truncates forward history.
#[cfg(not(feature = "ReactorNavigation"))]
#[derive(Clone)]
pub struct NavigationHistoryNavigationHistoryStateRow {

	/// The stack and its cursor under one lock.
	Inner:Arc<Mutex<History>>,
}

/// Tracks the editor navigation history stack (back/forward).
///
/// `ReactorNavigation` mode: one cheaply cloneable handle to the typed
/// navigation-history reactor that solely owns the aggregate.
#[cfg(feature = "ReactorNavigation")]
#[derive(Clone)]
pub struct NavigationHistoryNavigationHistoryStateRow {

	/// Handle to the navigation-history reactor.
	Handle:super::Reactor::Handle::Handle,
}

pub mod ImplDefault;

pub mod CanGoBack;

pub mod CanGoForward;

pub mod GoBack;

pub mod GoForward;

pub mod Push;

pub mod Clear;

pub mod GetStack;

#[cfg(all(test, not(feature = "ReactorNavigation")))]
impl NavigationHistoryNavigationHistoryStateRow {

	/// Test-only access to the shared history guard for invariant checks.
	pub(crate) fn Test_Inner(&self) -> &Arc<Mutex<History>> { &self.Inner }
}

#[cfg(not(feature = "ReactorNavigation"))]
use std::sync::Arc;

#[cfg(not(feature = "ReactorNavigation"))]
use parking_lot::Mutex;

#[cfg(not(feature = "ReactorNavigation"))]
use crate::{
	ApplicationState::State::FeatureState::Editor::NavigationHistory::History::NavigationHistoryHistory as History,
	dev_log,
};
