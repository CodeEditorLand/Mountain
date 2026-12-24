//! # LibraryMountain::Environment::Interface::TreeViewProvider::Events: tree-view interaction events
//!
//! ## Contract
//!
//! - `OnTreeNodeExpanded::Fn(<Environment>, <ViewIdentifier>, <ElementHandle>,
//!   <Expanded>) -> Result<(), Error_Common::Enum>`: logs and emits
//!   `TreeViewNodeExpanded` with `{elementHandle, expanded, viewId}`.
//! - `OnTreeSelectionChanged::Fn(<Environment>, <ViewIdentifier>,
//!   <SelectedHandles>) -> Result<(), Error_Common::Enum>`: logs and emits
//!   `TreeViewSelectionChanged` with `{selectedHandles, viewId}`.
//! - Refuses an emit failure with
//!   `Error_Common::Enum::UserInterfaceInteraction` (mechanism: `map_err` on
//!   the `emit` `Result`).
//!
//! ## Limits
//!
//! - Does not persist expansion or selection state in `TreeViewStateDTO`.
//! - Does not verify that the view exists before emitting.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Emits the tree-node expanded/collapsed event.
pub mod OnTreeNodeExpanded;

/// Emits the tree-selection changed event.
pub mod OnTreeSelectionChanged;
