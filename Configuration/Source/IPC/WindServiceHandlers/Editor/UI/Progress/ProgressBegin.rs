//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Progress::ProgressBegin: begin a progress report
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <Arguments>) -> Result<Value, String>`: handles
//!   wire method `progress:begin`; mints a unique `progress-<n>` id through the
//!   shared `NewID` sequence, emits Sky `ProgressBegin`
//!   (`sky://progress/begin`) with `{ id, location, title, cancellable }` and
//!   returns the id as a JSON string.
//! - `MUST` read location from argument 0 (default `"notification"`), title
//!   from argument 1 and `cancellable` from argument 2 (default `false`)
//!   (mechanism: `ArgStringOr`/`ArgString`/`ArgBool`).
//! - `MUST` return the derived id even when the emit fails (mechanism: emit
//!   result discarded with `let _`).
//!
//! ## Limits
//!
//! - The numeric suffix is shared with every other `NewID` caller, so it is
//!   unique but not contiguous per prefix.
//! - A missing or non-string title becomes the empty string.
//! - Does not verify that an earlier progress item with the same id has ended.
//! - The emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the outcome
//!   and counts a failed emit as a bounded gap under `ReactorBestEffort`; the
//!   emit result is still not returned to the caller.

/// Emits a progress-begin event and returns the derived id.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let Location = ArgStringOr(&Arguments, 0, "notification");

	let Title = ArgString(&Arguments, 1);

	let Cancellable = ArgBool(&Arguments, 2);

	let ID = NewID::Fn::Fn("progress");

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&ApplicationHandle,

		SkyEvent::Enum::ProgressBegin.AsStr(),

		json!({
			"cancellable": Cancellable,
			"id": ID,
			"location": Location,
			"title": Title,
		}),
	);

	Ok(json!(ID))
}

use serde_json::{Value, json};

use tauri::AppHandle;

use Common::IPC::SkyEvent;

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::{
	JSONValueHelpers::{
		ArgBool::Fn as ArgBool,
		ArgString::Fn as ArgString,
		ArgStringOr::Fn as ArgStringOr,
	},
	NewID,
};
