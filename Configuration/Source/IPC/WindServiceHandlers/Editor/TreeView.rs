//! # LibraryMountain::IPC::WindServiceHandlers::Editor::TreeView: tree child lookup
//!
//! ## Contract
//!
//! - `Query::Fn(<ApplicationHandle>, <RunTime>, <Arguments>) -> Result<Value,
//!   String>`: reads `viewId` and `treeItemHandle`, waits up to 5 s for the
//!   `cocoon-main` connection, sends the vanilla
//!   `ExtHostTreeViews.$getChildren(viewId, [handle]?)` request (`$getChildren`
//!   with `[viewId]` or `[viewId, [treeItemHandle]]`) with a 15 s timeout, and
//!   returns `{ "items": [...] }` with each entry carrying the full vanilla
//!   TreeItem state: `handle`, raw `label` (string or `{label, highlights}`),
//!   `isCollapsed`, `collapsibleState`, `icon` (flattened to a string),
//!   `description`, `tooltip`, `contextValue`, `command`, `resourceUri`,
//!   `accessibilityInformation` and any other fields the provider returned.
//! - `MUST` accept both the vanilla `[[index, ...items]]` tuple reply (items
//!   carry `collapsibleState` and a string or `{label}` label) and a legacy
//!   `{items}` reply (items carry `isCollapsed` and a string label), and coerce
//!   non-object/non-array responses and send errors to `{ "items": [] }`
//!   (mechanism: `Query::ItemsOf`, `Query::LabelOf`, `Query::IconOf`,
//!   `Query::IsCollapsedOf`).
//! - Refuses an empty `viewId` when no view id is present (mechanism: `Result`
//!   via `Err`).
//! - Refuses send errors by logging once per view and returning an empty item
//!   list (mechanism: `match` + `DebugOnce`).
//!
//! ## Limits
//!
//! - Does not retry after the connection wait or request timeout.
//! - Does not surface provider errors to the caller.
//! - Does not use `ApplicationHandle` or `RunTime`.
//! - A `{light, dark}` icon pair is flattened to one string (`light`, then
//!   `dark`); `command`/`tooltip`/`resourceUri`/`accessibilityInformation` are
//!   passed through unvalidated. The removed legacy gRPC `GetTreeChildren`
//!   handler's `GetTreeChildrenResponse` message still carries only `handle`,
//!   `label`, `isCollapsed` and `icon`; the live path is the vanilla
//!   `ExtHostTreeViews.$getChildren` request.
//! - `Change::CheckboxChanged::Fn(<ApplicationHandle>, <RunTime>, <Arguments>)
//!   -> Result<Value, String>`: reads `viewId` and `updates` (or
//!   `checkboxUpdates`), mirrors each `{ treeItemHandle, newState }` pair into
//!   `ActiveTreeViews[viewId].CheckboxStates`, and sends the
//!   `$treeView:checkboxChanged` notification to `cocoon-main` (Cocoon maps it
//!   to `ExtHostTreeViews.$changeCheckboxState(viewId, updates)`). Send errors
//!   are logged once per view and answered with `{ "ok": false }`.
//! - `Resolve::HasResolve::Fn(<ApplicationHandle>, <RunTime>, <Arguments>) ->
//!   Result<Value, String>`: reads `viewId`, sends
//!   `ExtHostTreeViews$hasResolve(viewId)` (5 s timeout after the standard 5 s
//!   connection wait), records the boolean in
//!   `ActiveTreeViews[viewId].HasResolve`, and returns it. Transport failures
//!   answer `false`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "TreeView/Query.rs"]
pub mod Query;

#[path = "TreeView/Change.rs"]
pub mod Change;

#[path = "TreeView/Resolve.rs"]
pub mod Resolve;
