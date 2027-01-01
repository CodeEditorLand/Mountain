//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Progress::ProgressEnd: end a progress report
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <Arguments>) -> Result<Value, String>`: handles
//!   wire method `progress:end`; emits Sky `ProgressEnd` (`sky://progress/end`)
//!   with `{ id }` from argument 0 and returns `null`.
//! - `MUST` return `null` even when the emit fails (mechanism: emit result
//!   discarded with `let _`).
//!
//! ## Limits
//!
//! - A missing or non-string id becomes the empty string (mechanism:
//!   `ArgString`).
//! - Does not verify that the id belongs to an active progress report.
//! - The emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the outcome
//!   and counts a failed emit as a bounded gap under `ReactorBestEffort`; the
//!   emit result is still not returned to the caller.

/// Emits the progress-end event for the id in argument 0.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(
	ApplicationHandle: AppHandle,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let ID = ArgString(&Arguments, 0);

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&ApplicationHandle,
		SkyEvent::Enum::ProgressEnd.AsStr(),
		json!({ "id": ID }),
	);

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"UI:ProgressEnd",
		),
	)
}

use serde_json::{Value, json};

use tauri::AppHandle;

use Common::IPC::SkyEvent;

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString;
