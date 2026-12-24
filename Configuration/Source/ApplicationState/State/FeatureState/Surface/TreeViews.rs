//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews: tree view table
//!
//! ## Contract
//!
//! - `Struct`: holds `ActiveTreeViews`, a `BBTreeMap<String,
//!   TreeViewStateDTO>` keyed by view id behind `Arc`.
//! - `GetAll() -> HashMap<String, TreeViewStateDTO>` and `Get(<ID>) ->
//!   Option<TreeViewStateDTO>`: clones of the stored views.
//! - `AddOrUpdate(<ID>, <TreeView>) -> ()`, `Remove(<ID>) -> ()`, `Clear() ->
//!   ()`, `Count() -> usize` and `Contains(<ID>) -> bool`: mutate and report
//!   the table.
//! - `SetVisible(<ID>, <Visible>) -> ()`: flips `IsVisible` on the entry under
//!   `<ID>`; a no-op when the view is not registered.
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
//! - `GetAll` collects into a `HashMap`, so its iteration order is unspecified.

/// Active tree views state containing tree views by ID.
#[derive(Clone)]
pub struct Struct {
	/// Active tree views organized by ID.
	pub ActiveTreeViews:Arc<BBTreeMap<String, TreeViewStateDTO>>,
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

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::Struct as TreeViewStateDTO;
use crate::dev_log;
