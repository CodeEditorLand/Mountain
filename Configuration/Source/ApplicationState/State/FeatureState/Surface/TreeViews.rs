//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews: tree view table
//!
//! ## Contract
//!
//! - `SurfaceTreeViews`: holds `ActiveTreeViews`, a `BBTreeMap<String,
//!   TreeViewStateDTO>` keyed by view id behind `Arc`.
//! - `GetAll() -> BBTreeMap<String, TreeViewStateDTO>` and `Get(<ID>) ->
//!   Option<TreeViewStateDTO>`: clones of the stored views.
//! - `AddOrUpdate(<ID>, <TreeView>) -> ()`, `Remove(<ID>) -> ()`, `Clear() ->
//!   ()`, `Count() -> usize` and `Contains(<ID>) -> bool`: mutate and report
//!   the table.
//! - `SetVisible(<ID>, <Visible>) -> ()`: flips `IsVisible` on the entry under
//!   `<ID>`; a no-op when the view is not registered.
//! - `SetExpanded(<ID>, <Handle>, <Expanded>) -> ()` and `SetSelection(<ID>,
//!   <Handles>) -> ()`: record per-item expansion and the ordered selection on
//!   the entry under `<ID>`; no-ops when the view is not registered.
//! - `MUST` hand out clones: a value from `Get` or `GetAll` is detached from
//!   the stored view.
//! - Refuses an unknown `<ID>`: `Get` returns `None` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - `SetVisible` does not create a missing entry; `BBTreeMap::update` yields
//!   no entry and the call ends silently.
//! - `AddOrUpdate` ignores the `Result` from `BBTreeMap::insert`; `Remove` and
//!   `Clear` ignore the removed value.
//! - `GetAll` collects into a `BBTreeMap`, so its iteration order is
//!   unspecified.
//!
//! ## Reactor-mode signature changes
//!
//! - Under `ReactorSurfaceState` the writers `AddOrUpdate`, `Remove`, `Clear`
//!   and `SetVisible` are `async fn`: each awaits the owning actor's reply
//!   after the new snapshot has been published. Their default-mode signatures
//!   and bodies are unchanged. Direct callers that mutated the map through
//!   `BBTreeMap::update` use the feature-on `Update` closure command instead.
//! - All readers (`GetAll`, `Get`, `Count`, `Contains`) keep their synchronous
//!   signatures in both modes.
//! - `Default` never spawns a task: a reactor-mode handle starts with an empty
//!   snapshot and lazily starts its actor on the first async write through a
//!   shared `tokio::sync::OnceCell`, so `TreeViews::default()` is valid outside
//!   a Tokio runtime.

/// Active tree views state containing tree views by ID.
#[derive(Clone)]
pub struct SurfaceTreeViews {
	/// Active tree views organized by ID.
	///
	/// Default mode: shared map mutated in place. `ReactorSurfaceState`:
	/// handle to the tree views reactor, which owns the map after start.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub ActiveTreeViews: Arc<BBTreeMap<String, TreeViewStateDTO>>,

	/// Active tree views organized by ID.
	///
	/// `ReactorSurfaceState` mode: handle reading the reactor's latest
	/// immutable snapshot and sending it typed commands.
	#[cfg(feature = "ReactorSurfaceState")]
	pub ActiveTreeViews: Reactor::Handle::Handle,
}

pub mod ImplDefault;

pub mod GetAll;

pub mod Get;

pub mod AddOrUpdate;

pub mod Remove;

pub mod Clear;

pub mod Count;

pub mod Contains;

pub mod SetVisible;

pub mod SetExpanded;

pub mod SetSelection;

#[cfg(feature = "ReactorSurfaceState")]
pub mod Update;

/// Typed tree views reactor (only compiled under `ReactorSurfaceState`).
#[cfg(feature = "ReactorSurfaceState")]
pub mod Reactor;

use std::sync::Arc;

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::DTO::Surface::TreeViewStateDTO::SurfaceTreeViewStateDTO as TreeViewStateDTO,
	dev_log,
};
