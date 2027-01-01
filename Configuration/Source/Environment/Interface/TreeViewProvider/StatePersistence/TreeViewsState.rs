//! # LibraryMountain::Environment::Interface::TreeViewProvider::StatePersistence::TreeViewsState: shared tree-view map alias
//!
//! ## Contract
//!
//! - `StatePersistenceTreeViewsState`: the shared `ActiveTreeViews` map
//!   (`Arc<BBTreeMap<String, TreeViewStateDTO>>`).
//!
//! ## Limits
//!
//! - Alias only; the map owner is `ApplicationState.Feature.TreeViews`.

/// The shared `ActiveTreeViews` map.
pub(crate) type StatePersistenceTreeViewsState =
	Arc<BBTreeMap<String, TreeViewStateDTO>>;

use std::sync::Arc;

use bbtree::BBTreeMap;

use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::SurfaceTreeViewStateDTO as TreeViewStateDTO;
