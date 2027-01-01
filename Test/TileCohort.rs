//! # LibraryMountain::Test::TileCohort: first tile cohort tests (Phase 1)
//!
//! ## Contract
//!
//! - `GetConfiguration_Resolves_Key_Or_Refuses`: proves `getConfiguration`
//!   returns the read instruction for `[key]`, `{"key": key}` and `{"0": key}`
//!   and refuses a missing key and a non-string key with the Mountain errors.
//! - `ExecuteCommand_Resolves_ID_Args_And_Fallback`: proves `executeCommand`
//!   parses `{"command","args"}`, `{"commandID","arguments"}` and `[id, args]`
//!   and emits the Cocoon fallback
//!   (`ExtHostCommands.ExecuteContributedCommand`, 30 s).
//! - `ShowInformationMessage_Resolves_Message_And_Items`: proves
//!   `showInformationMessage` returns the `info` message instruction with items
//!   or `null` and a `success: true`.
//! - `MainThreadCommandsExecuteCommand_Resolves_Through_Generated_Dispatch`:
//!   proves the RPC tile classifies the surface through
//!   `RPC::Dispatch::Resolve_Method::Fn` to a `Handler` with a dispatch row.
//! - `Tiles_Implement_Surface_Contract_And_Name_Evidence`: proves every tile
//!   implements `Surface` with its exact identity and non-empty `EVIDENCE`.
//! - `ShowWarningAndErrorMessages_Resolve_Severity_And_Items`: proves the
//!   warning/error message tiles return their severity instructions and refuse
//!   non-JSON arguments.
//! - `GetCommands_Resolves_Provider_Instruction`: proves `getCommands` returns
//!   the list instruction and ignores arguments.
//! - `ApplyEditAndSaveAll_Relay_Editor_Events`: proves `applyEdit` and
//!   `saveAll` return their `sky://editor/*` relay events with normalized
//!   payloads.
//! - `NewAppInstall_Resolves_False`: proves the `env.isNewAppInstall` tile
//!   returns `false` for any JSON arguments, refuses non-JSON arguments, and
//!   carries its exact surface identity; also proves the documented distinction
//!   from `InitData.environment.isNewAppInstall`, whose shared storage-marker
//!   helper is `true` for a fresh profile and `false` once
//!   `User/globalStorage/storage.json` exists, and that `telemetryInfo` uses
//!   the fixed 2024-01-01 `firstSessionDate` seed.
//! - `Authored_Overrides_Classify_Notifications_As_Discard_And_Tiles_As_Native`:
//!   proves the 221 classified `Override` rows are sorted, marks
//!   `onDid*`/`onWill*`/`register*` surfaces `Discard` (`StockExtHost:*` typed
//!   reasons, 170 rows), marks the manual-tile Resolve surfaces `Native` (47
//!   rows), marks the manual-tile Relay surfaces `Relay` (3 rows), carries the
//!   one explicit `Passthrough` row (`VSCodeAPI/env/openExternal`), and that
//!   the four families partition the table.
//!
//! ## Limits
//!
//! - Pure decision tests: no runtime, provider, Tauri handle or Vine client is
//!   constructed.
//! - Requires `Surface_Generated`; compiled out of the default feature set.

#![cfg(feature = "Surface_Generated")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

#[path = "TileCohort/Layers.rs"]
pub mod Layers;

#[path = "TileCohort/Tiles.rs"]
pub mod Tiles;

#[path = "TileCohort/Support.rs"]
mod Support;

mod OverrideSurfaces {
	pub fn Rows() -> &'static [&'static Common::Notice::SurfaceDescriptor] {
		LibraryMountain::Surface::Projection::Surfaces::Override_Rows()
	}
}
