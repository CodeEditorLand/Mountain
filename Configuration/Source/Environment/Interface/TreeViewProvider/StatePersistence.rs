//! # LibraryMountain::Environment::Interface::TreeViewProvider::StatePersistence: tree-view state persistence
//!
//! ## Contract
//!
//! - `PersistTreeViewState::Fn(<Environment>, <ViewIdentifier>) ->
//!   Result<Value, Error_Common::Enum>`: reads `ActiveTreeViews` and returns
//!   `{Badge, CanSelectMany, Description, HasHandleDrag, HasHandleDrop,
//!   IsVisible, Message, Title, ViewIdentifier}` JSON.
//! - `RestoreTreeViewState::Fn(<Environment>, <ViewIdentifier>, <StateValue>)
//!   -> Result<(), Error_Common::Enum>`: applies persisted `Title`,
//!   `Description`, `Message`, `Badge`, `CanSelectMany`, `HasHandleDrag`,
//!   `HasHandleDrop` and `IsVisible` under the map update guard, then emits
//!   `TreeViewRestoreState` with `{state, viewId}` after dropping the guard.
//! - `MUST NOT` hold the `ActiveTreeViews` guard across the emit; a listener
//!   may re-read the map (covered by the re-entrancy test).
//! - Refuses an unknown view with
//!   `Error_Common::Enum::TreeViewProviderNotFound` (mechanism:
//!   `Option`/`match` on the `read`/`update` result), and an emit failure with
//!   `Error_Common::Enum::UserInterfaceInteraction` (mechanism: `map_err`).
//!
//! ## Limits
//!
//! - Restores the view-level fields listed above only; per-item expansion,
//!   selection, scroll position, column widths, sorting and provider-specific
//!   state are neither saved nor applied, and tree items themselves are not
//!   persisted.
//! - `Badge` is restored through `SetBadge` (capped at 2,048 bytes); a longer
//!   persisted badge is skipped and the failure is logged.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Persists the current state of a tree view as JSON.
pub mod PersistTreeViewState;

/// Restores a tree view's persisted state and emits the restore event.
pub mod RestoreTreeViewState;

/// Applies the persisted fields under the map update guard.
pub mod RestoreTreeViewStateWith;

/// The shared `ActiveTreeViews` map alias.
pub mod TreeViewsState;

#[cfg(test)]
mod Test;
