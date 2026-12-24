//! # LibraryMountain::Environment::Interface::TreeViewProvider::StatePersistence::TreeViewsState: shared tree-view map alias
//!
//! ## Contract
//!
//! - `Type`: the shared `ActiveTreeViews` map (`Arc<BBTreeMap<String,
//!   TreeViewStateDTO>>`).
//!
//! ## Limits
//!
//! - Alias only; the map owner is `ApplicationState.Feature.TreeViews`.

use std::sync::Arc;

use bbtree::BBTreeMap;

use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::Struct as TreeViewStateDTO;

/// The shared `ActiveTreeViews` map.
pub(crate) type Type = Arc<BBTreeMap<String, TreeViewStateDTO>>;
