//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Configuration::Router: config dispatch
//!
//! ## Contract
//!
//! - `route(RunTime:Arc<ApplicationRunTime>,
//!   ApplicationHandle:tauri::AppHandle, command:&str, Arguments:Vec<Value>) ->
//!   Option<Result<Value, String>>`: dispatches the
//!   `configuration:get`/`:getValue`/`:lookup`, `:update`/`:updateValue`,
//!   `:onDidChange`, `:inspect`, `environment:get` and
//!   `workbench:getConfiguration` commands.
//! - `configuration:inspect` reads the key in argument 0 and the optional
//!   `Overrides::DTOOverrides` in argument 1, and answers the scope object `{ value,
//!   defaultValue, userValue, workspaceValue, workspaceFolderValue, memoryValue
//!   }`; when the provider has no per-scope entry it falls back to the merged
//!   value.
//! - `MUST` NOT emit `sky://configuration/changed` itself: the provider's
//!   `UpdateConfigurationValue` already emits it once per successful write
//!   (mechanism: delegate and return the result unchanged).
//! - `MUST` acknowledge `configuration:onDidChange` with `Value::Null`.
//! - Refuses any other command with `None` (mechanism: `match` `_` arm).
//! - Refuses `configuration:inspect` provider errors by returning an all-null
//!   scope object (mechanism: `match` on `Result`).
//!
//! ## Limits
//!
//! - Does not duplicate the provider's `sky://configuration/changed` emit.
//! - On `inspect` with no per-scope result, falls back to the merged
//!   `configuration:get` value and returns `Null` when that lookup fails.
//! - Does not verify the shape of the arguments before delegating.

#[path = "Router/NullScope.rs"]
pub mod NullScope;

#[path = "Router/ScopeObject.rs"]
pub mod ScopeObject;

#[path = "Router/route.rs"]
pub mod route;
