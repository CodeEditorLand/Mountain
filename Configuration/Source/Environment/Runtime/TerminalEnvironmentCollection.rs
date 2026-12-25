//! # LibraryMountain::Environment::Runtime::TerminalEnvironmentCollection: global environment-variable mutation registry
//!
//! ## Contract
//!
//! - `Replace` / `Append` / `Prepend(<ExtensionID>, <Variable>, <Value>)`:
//!   upsert the extension's collection and record a `Mutator` of that kind for
//!   `<Variable>`.
//! - `Delete(<ExtensionID>, <Variable>)` / `Clear(<ExtensionID>)`: remove one
//!   mutation or all mutations for the extension; unknown ids are a no-op.
//! - `SetPersistent(<ExtensionID>, <Persistent>)` /
//!   `SetDescription(<ExtensionID>, <Description>)`: set collection metadata.
//! - `ApplyToEnvironment(<Map>)`: snapshots the registry and applies every
//!   mutation to `<Map>` in snapshot iteration order (`Replace`, `Append` or
//!   `Prepend` against the map's current value).
//! - `ParsePayload(<Value>) -> (String, String, String)`: extracts
//!   `extensionId`, `variable` and `value`; missing fields become empty
//!   strings.
//! - `Serialize() -> Value`: snapshots every non-empty extension collection
//!   into the `[extensionId, [[variable, { type, value, variable }], ...]]`
//!   shape `$initEnvironmentVariableCollections` carries, so the extension
//!   host's `vscode.window.environmentVariableCollection` reflects the registry
//!   after a restart.
//! - `MUST` keep the registry in process-global state (`OnceLock<BBTreeMap>`);
//!   nothing is persisted to disk.
//!
//! ## Limits
//!
//! - Cross-extension ordering for the same variable is not guaranteed; it
//!   follows registry iteration order.
//! - `Delete` and `Clear` leave an empty extension entry in the registry.
//! - `ParsePayload` ignores `persistent` and `description` payload fields.
//! - `ApplyToEnvironment` does not clear the registry or the map.

pub mod Apply;

pub mod Mutations;

pub mod State;

pub mod Types;

#[cfg(test)]
mod Test;
