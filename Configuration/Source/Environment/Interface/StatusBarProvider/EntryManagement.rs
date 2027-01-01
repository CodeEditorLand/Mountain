//! # LibraryMountain::Environment::Interface::StatusBarProvider::EntryManagement: status-bar entry creation and disposal
//!
//! ## Contract
//!
//! - `SetStatusBarEntryImpl(<Env>, <Entry>) -> Result<(), Error_Common::Enum>`:
//!   inserts `Entry` into `ActiveStatusBarItems` keyed by `EntryIdentifier` and
//!   emits `StatusBarSetEntry` with the wire payload, then sends the entry as a
//!   `StatusBarItemDTO` to Cocoon through
//!   `ExtHostStatusBar$acceptStaticEntries` so the ext host's static-entry map
//!   mirrors the workbench entry (matching `mainThreadStatusBar.ts`).
//! - `ReplayStatusBarEntries(<Env>)`: sends every entry currently in
//!   `ActiveStatusBarItems` as one `ExtHostStatusBar$acceptStaticEntries` batch
//!   so a freshly connected extension host learns the entries that already
//!   exist (matching `mainThreadStatusBar.ts`'s startup `getEntries()` replay).
//!   Called once when the Cocoon sidecar connects, then retried across the
//!   ext-host handshake window by the caller (accepting the same rows is
//!   idempotent because the ext-host map is keyed by `entryID`).
//! - `DisposeStatusBarEntryImpl(<Env>, <EntryID>) -> Result<(),
//!   Error_Common::Enum>`: removes the entry and emits `StatusBarDisposeEntry`.
//! - Emits route through `IPC::SkyEmit::LogSkyEmit` (main-targeted status-bar
//!   channel, logged and accounted); emit failures are refused with
//!   `Error_Common::Enum::UserInterfaceInteraction` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `SetStatusBarEntryImpl` emits even when it overwrites an existing entry;
//!   create and update are not distinguished.
//! - `DisposeStatusBarEntryImpl` ignores the removal result and emits even for
//!   an unknown entry.
//! - The `$acceptStaticEntries` send is best-effort (a failed send is ignored)
//!   and is repeated on overwrite; the ext-host map is keyed by `entryID`, so a
//!   repeat updates the same row. Dispose does not remove the ext-host row
//!   because this ext-host protocol exposes no static-entry removal method
//!   (upstream `mainThreadStatusBar.ts` ignores `removed` events for the same
//!   reason; `ExtHostStatusBar.$acceptStaticEntries` only inserts). Mountain's
//!   own `ActiveStatusBarItems` map does remove the disposed entry.
//! - Only a string `tooltip` and a string/`{ id }` `command` are forwarded;
//!   markdown tooltips and other command shapes are omitted from the DTO.

/// StaticEntryDTOOf.
pub mod StaticEntryDTOOf;

/// SendStaticEntries.
pub mod SendStaticEntries;

/// ReplayStatusBarEntries.
pub mod ReplayStatusBarEntries;

/// SetStatusBarEntryImpl.
pub mod SetStatusBarEntryImpl;

/// CommandIDOf.
pub mod CommandIDOf;

/// TooltipTextOf.
pub mod TooltipTextOf;

/// DisposeStatusBarEntryImpl.
pub mod DisposeStatusBarEntryImpl;

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _, SkyEvent},
	StatusBar::DTO::StatusBarDTORow,
};

use serde_json::{Value, json};

use tauri::Emitter;

use super::super::super::{MountainEnvironment::MountainEnvironment, Utility};

use crate::dev_log;
