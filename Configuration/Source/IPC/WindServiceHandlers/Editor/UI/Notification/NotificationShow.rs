//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Notification::NotificationShow: show a notification and return its id
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <Arguments>) -> Result<Value, String>`: handles
//!   wire method `notification:show`; mints a `notification-N` id with `NewID`,
//!   emits Sky `NotificationShow` (`sky://notification/show`) with `{ id,
//!   message, severity, actions }` and returns the id as a JSON string.
//! - `MUST` read message from argument 0, severity from argument 1 (default
//!   `"info"`) and actions from argument 2 (default `[]`) (mechanism:
//!   `ArgString`/`ArgStringOr`/`ArgVal` plus the `null` check).
//! - `MUST` return the minted id even when the emit fails (mechanism: emit
//!   result discarded with `let _`).
//!
//! ## Limits
//!
//! - A missing or non-string message becomes the empty string.
//! - A non-array actions value is passed through unchanged; only `null` or a
//!   missing argument becomes `[]`.
//! - The numeric suffix comes from the process-wide `NewID` counter, so ids are
//!   unique but not contiguous per prefix.
//! - The emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the outcome
//!   and counts a failed emit as a bounded gap under `ReactorBestEffort`; the
//!   emit result is still not returned to the caller.

/// Emits a notification-show event and returns the minted id.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let Message = ArgString(&Arguments, 0);

	let Severity = ArgStringOr(&Arguments, 1, "info");

	let Actions = {
		let V = ArgVal(&Arguments, 2);

		if V.is_null() { json!([]) } else { V }
	};

	let ID = NewID::Fn::Fn("notification");

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&ApplicationHandle,

		SkyEvent::Enum::NotificationShow.AsStr(),

		json!({
			"actions": Actions,
			"id": ID,
			"message": Message,
			"severity": Severity,
		}),
	);

	Ok(json!(ID))
}

use serde_json::{Value, json};

use tauri::AppHandle;

use Common::IPC::SkyEvent;

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::{
	JSONValueHelpers::{
		ArgString::Fn as ArgString,
		ArgStringOr::Fn as ArgStringOr,
		ArgVal::Fn as ArgVal,
	},
	NewID,
};
