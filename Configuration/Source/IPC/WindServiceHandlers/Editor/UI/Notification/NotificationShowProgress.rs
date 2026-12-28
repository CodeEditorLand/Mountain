//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Notification::NotificationShowProgress: begin a notification progress item
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <Arguments>) -> Result<Value, String>`: handles
//!   wire method `notification:showProgress`; mints a `progress-N` id with
//!   `NewID`, emits Sky `NotificationProgressBegin`
//!   (`sky://notification/progress-begin`) with `{ id, title, cancellable }`
//!   and returns the id as a JSON string.
//! - `MUST` take the title from argument 0 and `cancellable` from argument 1
//!   (default `false`) (mechanism: `ArgString`/`ArgBool`).
//! - `MUST` mint an id that does not repeat within the process (mechanism:
//!   `NewID` shared `AtomicU64` sequence).
//! - `MUST` return the minted id even when the emit fails (mechanism: emit
//!   result discarded with `let _`).
//!
//! ## Limits
//!
//! - Does not emit a location field; the progress item is identified only by id
//!   and title.
//! - A missing or non-string title becomes the empty string.
//! - The numeric suffix is shared with every other `NewID` caller, so it is
//!   unique but not contiguous per prefix.
//! - The emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the outcome
//!   and counts a failed emit as a bounded gap under `ReactorBestEffort`; the
//!   emit result is still not returned to the caller.

/// Emits a progress-begin notification event and returns the minted id.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let Title = ArgString(&Arguments, 0);

	let Cancellable = ArgBool(&Arguments, 1);

	let ID = NewID::Fn::Fn("progress");

	// With `ReactorNotificationProgress` the actor owns the active item and
	// emits the begin event; `false` is the explicit passthrough fallback to
	// the legacy inline emit (unknown/closed actor).
	#[cfg(feature = "ReactorNotificationProgress")]
	{
		if !crate::IPC::NotificationProgress::Begin(
			&ApplicationHandle,

			ID.clone(),

			Title.clone(),

			Cancellable,
		)
		.await
		{
			let _ = crate::IPC::SkyEmit::LogSkyEmit(
				&ApplicationHandle,

				SkyEvent::Enum::NotificationProgressBegin.AsStr(),

				json!({
					"cancellable": Cancellable,
					"id": ID,
					"title": Title,
				}),
			);
		}
	}

	#[cfg(not(feature = "ReactorNotificationProgress"))]
	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&ApplicationHandle,

		SkyEvent::Enum::NotificationProgressBegin.AsStr(),

		json!({
			"cancellable": Cancellable,
			"id": ID,
			"title": Title,
		}),
	);

	Ok(json!(ID))
}

use serde_json::{Value, json};

use tauri::AppHandle;

use Common::IPC::SkyEvent;

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::{
	JSONValueHelpers::{ArgBool::Fn as ArgBool, ArgString::Fn as ArgString},
	NewID,
};
