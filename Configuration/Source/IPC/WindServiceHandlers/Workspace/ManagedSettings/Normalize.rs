//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::Normalize: flatten managed settings into a dot-key bag
//!
//! ## Contract
//!
//! - `Entry::Raw::Fn(<Value>) -> Value`: returns the value unchanged when it is
//!   a JSON object, otherwise `{}`.
//! - `Entry::Managed::Fn(<Raw>) -> Value`: normalizes a managed-settings object
//!   into the canonical dot-key bag; scalar leaves flatten into dot keys,
//!   structured settings (`permissions.*`, `vscode.allowedHarnesses`, sandbox
//!   host/path lists, `enabledPlugins`, `strictKnownMarketplaces`, MCP
//!   allow/deny lists, `extraKnownMarketplaces`,
//!   `telemetry.resourceAttributes`/`headers`, `autoTier`, `fusionTier`) are
//!   carried as JSON strings, and an object-shaped `telemetry`/`communication`
//!   block with no leaves keeps a `{}` anchor.
//! - Refuses a non-object document by returning `{}` (mechanism: `match`/
//!   `Option`).
//! - Refuses a structured setting of the wrong shape by omitting it, except
//!   pass-through keys which are carried whatever their shape (mechanism:
//!   `match`/`Option`).
//! - Refuses prototype-polluting keys (`__proto__`, `constructor`, `prototype`)
//!   in encoded maps by skipping them (mechanism: `match`/ `continue`).
//!
//! ## Limits
//!
//! - Does not validate keys or values beyond the shape rules above; future
//!   permission keys with no scalar leaves are carried as serialized JSON.
//! - Does not merge channels or decide precedence; it only normalizes one
//!   document.
//!
//! Because: the key set and encoders mirror the pinned VS Code
//! `normalizeManagedSettings` so policy consumers see the same dot-key bag.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Contract;

pub mod Entry;

pub mod Flatten;

pub mod Encode;

#[cfg(test)]
mod Test;
