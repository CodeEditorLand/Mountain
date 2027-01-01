//! # LibraryMountain::Environment::Interface::TreeViewProvider::Registration: tree-view provider registration
//!
//! ## Contract
//!
//! - `RegisterTreeDataProvider::Fn(<Environment>, <ViewIdentifier>, <Options>)
//!   -> Result<(), Error_Common::Enum>`: deserialises `Options` into
//!   `Common::TreeView::DTO::Options::DTOOptionsRow`, inserts a
//!   `TreeViewStateDTO` into `ActiveTreeViews` under `<ViewIdentifier>` with
//!   `SideCarIdentifier = "cocoon-main"`, and emits `TreeViewCreate` with
//!   `{options, viewId}`.
//! - `UnregisterTreeDataProvider::Fn(<Environment>, <ViewIdentifier>) ->
//!   Result<(), Error_Common::Enum>`: removes the view from `ActiveTreeViews`
//!   and emits `TreeViewDispose` with `{viewId}`.
//! - `MUST` overwrite any existing `ActiveTreeViews` entry for the same view.
//! - Refuses invalid options with `Error_Common::Enum::InvalidArgument {
//!   ArgumentName: "Options" }` (mechanism: `serde_json::from_value` `Result`),
//!   and an emit failure with `Error_Common::Enum::UserInterfaceInteraction`
//!   (mechanism: `map_err`).
//!
//! ## Limits
//!
//! - Does not validate options beyond deserialising `Options::DTOOptionsRow`.
//! - Hard-codes the sidecar identifier to `cocoon-main`.
//! - Does not verify that a view exists on unregistration; the removal result
//!   is ignored and `TreeViewDispose` is emitted regardless.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Registers a tree data provider for a view.
pub mod RegisterTreeDataProvider;

/// Unregisters a tree data provider for a view.
pub mod UnregisterTreeDataProvider;
