//! # LibraryMountain::FileSystem: workspace file explorer
//!
//! ## Contract
//!
//! - `Struct::MountainFileSystem` (native read-only tree-view provider)
//!   implements `Common::Environment::RuntimeEnvironment` and
//!   `Common::TreeView::Provider::Trait`.
//! - `Struct::New::Fn(<AppHandle>) -> Struct::MountainFileSystem`: builds the
//!   provider.
//! - `GetChildren(<ViewIdentifier>, <ElementHandle>) -> Result<Vec<Value>,
//!   Error_Common::Enum>`: with `None` returns workspace-folder roots as
//!   directory items; with `Some(handle)` parses a file URI and reads that
//!   directory via `ReadDirectory`.
//! - `GetTreeItem(<ViewIdentifier>, <ElementHandle>) -> Result<Value,
//!   Error_Common::Enum>`: builds one VS Code-shaped item; a directory is
//!   collapsible, a file carries a `vscode.open` command.
//! - Push methods (`RegisterTreeDataProvider`, `UnregisterTreeDataProvider`,
//!   `RevealTreeItem`, `RefreshTreeView`, `SetTreeViewMessage`,
//!   `SetTreeViewTitle`, `SetTreeViewBadge`, `OnTreeNodeExpanded`,
//!   `OnTreeSelectionChanged`, `RestoreTreeViewState`) are no-ops returning
//!   `Ok(())`; `PersistTreeViewState` returns `{"supported": false}`.
//! - Refuses a handle that is not a valid URI or not a file path with
//!   `Error_Common::Enum::InvalidArgument` (mechanism: `map_err` on
//!   `URL::parse`/`to_file_path`); `ReadDirectory` errors propagate.
//!
//! ## Limits
//!
//! - Read-only: push methods have no side effects.
//! - `GetTreeItem` decides directory status from a trailing `/` or filesystem
//!   `is_dir()`, not from a stored DTO.
//! - Items are built directly from `ReadDirectory` entries; no state is
//!   persisted.
//!
//! ## Hierarchy
//!
//! - `Struct`: the provider type, its methods (`New`, `CreateTreeItemDTO`) and
//!   its trait impls (`ImplEnvironment`, `ImplTreeViewProvider`).

pub mod Struct;
