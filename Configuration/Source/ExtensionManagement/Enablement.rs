//! # LibraryMountain::ExtensionManagement::Enablement: which extensions are turned off
//!
//! ## Contract
//!
//! - `Query::Disabled::Fn(<Environment>) -> Vec<String>`: reads the global and
//!   workspace memento at the generated `DisabledExtensionsStoragePath` key and
//!   returns lowercased, sorted, deduplicated ids. Workspace-level overrides
//!   stored at `EnabledExtensionsStoragePath` (global and workspace) are
//!   subtracted, so an extension disabled globally but re-enabled in the
//!   workspace is not reported disabled.
//! - `Query::IsDisabled::Fn(<Environment>, <ID>) -> bool`: case-insensitive
//!   membership in `Query::Disabled::Fn`.
//! - `Query::Parse::Fn(<Value>) -> Vec<String>`: parses a JSON string, array of
//!   `{id}` or array of strings into lowercased, sorted, deduplicated ids.
//! - `Persist::SetDisabled::Fn(<Environment>, <IDs>)`: normalises the ids
//!   (lowercase, sorted, deduplicated) and writes `[{id}]` JSON under the
//!   storage key to the global memento and the storage provider.
//! - `Persist::SetDisabledScoped::Fn(<Environment>, <IDs>, <Workspace>)`: the
//!   same write for either the global scope (`Workspace = false`) or the
//!   workspace memento and workspace storage provider (`Workspace = true`).
//! - `Persist::SetEnabledScoped::Fn(<Environment>, <IDs>, <Workspace>)`: the
//!   same write for the generated `EnabledExtensionsStoragePath` key, used by
//!   the workspace `extensionsIdentifiers/enabled` override list. Callers that
//!   change the effective disabled set call `Delta::Sync::Fn` afterwards.
//! - `Delta::Remember::Fn(<Environment>)`: records the current disabled set as
//!   the host's last-applied state.
//! - `Delta::Sync::Fn(<Environment>)`: diffs the current set against the
//!   recorded set and sends `$deltaExtensions` for newly disabled and
//!   re-enabled scanned extensions.
//! - Refuses a malformed stored list by treating it as empty (mechanism:
//!   `Query::Collect::Fn` ignores parse errors), and skips an id not in
//!   `ScannedExtensions` instead of sending an empty object (mechanism: `match`
//!   on `Option`).
//!
//! ## Limits
//!
//! - `SetDisabled::Fn` logs storage-provider errors and does not call
//!   `Delta::Sync::Fn`; the `extensions:setDisabled` router calls
//!   `Delta::Sync::Fn` after the write.
//! - `SetEnabledScoped::Fn` has the same storage-provider error policy; the
//!   `extensions:setEnabled` router calls `Delta::Sync::Fn` after the write.
//! - `Delta::Sync::Fn` records the current set and returns without sending when
//!   no prior `Delta::Remember::Fn` has run.
//! - `Delta::Applied::Const` is a process-wide static and tracks only one
//!   environment state.
//!
//! Because: Mountain serves the extension list to both the workbench and
//! Cocoon, so it must honour the same disabled list or Cocoon keeps activating
//! disabled extensions.

/// Read and parse the disabled-extension sets.
pub mod Query;

/// Write disabled and enabled override lists.
pub mod Persist;

/// Remember and sync the disabled set to the extension host.
pub mod Delta;

/// Persisted extension metadata (`pinned`, `preRelease`, ...).
pub mod Metadata;

#[cfg(test)]
mod Test;
