//! # LibraryMountain::ApplicationState::DTO::Surface::TreeViewStateDTO: tree-view registration state
//!
//! ## Contract
//!
//! - `New(<ViewIdentifier>, <Provider>, <SideCarIdentifier>, <CanSelectMany>,
//!   <HasHandleDrag>, <HasHandleDrop>) -> Result<TreeViewStateDTO, String>`:
//!   creates hidden state with empty message, title, description and badge.
//! - `SetMessage`, `SetTitle`, `SetDescription`, `SetBadge`: set optional text
//!   within 1,024, 256, 512 and 2,048 bytes.
//! - `IsNative() -> bool` and `IsProxy() -> bool`: true when `Provider` or
//!   `SideCarIdentifier` is `Some`.
//! - `CheckboxStates` holds per-item checkbox state keyed by tree item handle
//!   (written by the `tree:checkboxChanged` IPC handler), `ExpandedNodes` holds
//!   per-item expansion state keyed by tree item handle, `SelectedHandles`
//!   holds the ordered selection, and `HasResolve` caches the `$hasResolve`
//!   answer (written by `tree:hasResolve`). `SetExpanded` and `SetSelection`
//!   own the per-item state writes; `PersistTreeViewState` /
//!   `RestoreTreeViewState` include them.
//! - Refuses an identifier over 128 bytes or a text field over its cap
//!   (mechanism: `Result` with `String`).
//!
//! ## Limits
//!
//! - Not serialisable: `Provider` holds `Arc<dyn Trait>`; state is in-memory
//!   only.

/// Holds the static options and provider for a tree view instance registered
/// by an extension or natively, tracked in `ApplicationState`.
///
/// Holds either a native (Rust) provider or metadata for a proxied (extension)
/// provider. Not serialisable because `Provider` holds `Arc<dyn Trait>`.
#[derive(Clone)]
pub struct SurfaceTreeViewStateDTO {
	/// The unique identifier for this tree view.
	pub ViewIdentifier: String,

	/// A reference to the native provider, if one exists for this view.
	/// This will be `None` for extension-provided (proxied) tree views.
	pub Provider: Option<
		Arc<dyn TreeView::Provider::TreeViewProviderTrait + Send + Sync>,
	>,

	/// The identifier of the sidecar process that hosts the provider logic.
	/// This will be `Some` for extension-provided (proxied) tree views.
	pub SideCarIdentifier: Option<String>,

	/// Whether the tree view supports selecting multiple items.
	pub CanSelectMany: bool,

	/// Whether the tree view supports drag and drop for its items.
	pub HasHandleDrag: bool,

	/// Whether the tree view supports dropping items onto it.
	pub HasHandleDrop: bool,

	/// An optional message to display in the tree view's UI.
	pub Message: Option<String>,

	/// The title of the tree view.
	pub Title: Option<String>,

	/// An optional description that appears with the title.
	pub Description: Option<String>,

	/// Badge to display on the tree view (typically a count or string)
	pub Badge: Option<String>,

	/// Whether the tree view panel is currently visible in the workbench.
	pub IsVisible: bool,

	/// Per-item checkbox state keyed by tree item handle.
	pub CheckboxStates: Arc<BBTreeMap<String, bool>>,

	/// Per-item expansion state keyed by tree item handle.
	pub ExpandedNodes: Arc<BBTreeMap<String, bool>>,

	/// Ordered selected tree item handles.
	pub SelectedHandles: Arc<Vec<String>>,

	/// Whether the provider implements `resolveTreeItem` (`$hasResolve`).
	pub HasResolve: bool,
}

mod Support;

pub mod New;

pub mod SetMessage;

pub mod SetTitle;

pub mod SetDescription;

pub mod SetBadge;

pub mod SetExpanded;

pub mod SetSelection;

pub mod IsNative;

pub mod IsProxy;

use std::sync::Arc;

use bbtree::BBTreeMap;
use Common::{TreeView, TreeView::Provider::TreeViewProviderTrait as _};
