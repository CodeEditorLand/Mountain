//! # LibraryMountain::Environment::Interface::TreeViewProvider::UIState: tree-view UI property updates
//!
//! ## Contract
//!
//! - `SetTreeViewMessage::Fn(<Environment>, <ViewIdentifier>, <Message>) ->
//!   Result<(), Error_Common::Enum>`: updates `ActiveTreeViews` `Message` and
//!   emits `TreeViewSetMessage` with `{message, viewId}`.
//! - `SetTreeViewTitle::Fn(<Environment>, <ViewIdentifier>, <Title>,
//!   <Description>) -> Result<(), Error_Common::Enum>`: updates `Title` and
//!   `Description` and emits `TreeViewSetTitle` with `{description, title,
//!   viewId}`.
//! - `SetTreeViewBadge::Fn(<Environment>, <ViewIdentifier>, <Badge>) ->
//!   Result<(), Error_Common::Enum>`: stores `Badge.to_string()` via `SetBadge`
//!   when `Some` and emits `TreeViewSetBadge` with `{badge, viewId}`.
//! - Refuses an emit failure with
//!   `Error_Common::Enum::UserInterfaceInteraction` (mechanism: `map_err`); a
//!   `SetBadge` failure is logged and does not fail the call (mechanism:
//!   `match` on the `Result`).
//!
//! ## Limits
//!
//! - Does not create a view or report a missing view: `update` on an absent key
//!   is a no-op and the event still emits.
//! - Does not clear a stored badge when `Badge` is `None`; only the event is
//!   emitted.
//! - Does not return a badge-set failure to the caller.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Updates the tree view badge.
pub mod SetTreeViewBadge;

/// Updates the tree view message.
pub mod SetTreeViewMessage;

/// Updates the tree view title and description.
pub mod SetTreeViewTitle;
