//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Notification::NotificationUpdateProgress: update a notification progress item
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <Arguments>) -> Result<Value, String>`: handles
//!   wire method `notification:updateProgress`; emits Sky
//!   `NotificationProgressUpdate` (`sky://notification/progress-update`) with
//!   `{ id, increment, message }` from arguments 0-2 and returns `null`.
//! - `MUST` return `null` even when the emit fails (mechanism: emit result
//!   discarded with `let _`).
//!
//! ## Limits
//!
//! - Missing or mistyped arguments default to `""` (id, message) and `0.0`
//!   (increment) (mechanism: `ArgString`/`ArgF64`).
//! - Does not verify that the id belongs to an active progress item.
//! - The emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the outcome
//!   and counts a failed emit as a bounded gap under `ReactorBestEffort`; the
//!   emit result is still not returned to the caller.

/// Emits a progress-update event for the id in argument 0.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let ID = ArgString(&Arguments, 0);

	let Increment = ArgF64(&Arguments, 1);

	let Message = ArgString(&Arguments, 2);

	// With `ReactorNotificationProgress` the actor owns per-id state,
	// coalesces bursts inside its window, dedups repeated zero-increment
	// messages and emits the coalesced update itself. `false` keeps the legacy
	// inline emit for ids the actor does not own (or a closed actor).
	#[cfg(feature = "ReactorNotificationProgress")]
	{
		if !crate::IPC::NotificationProgress::Update(
			&ApplicationHandle,

			ID.clone(),

			Message.clone(),

			Increment,
		)
		.await
		{
			let _ = crate::IPC::SkyEmit::LogSkyEmit(
				&ApplicationHandle,

				SkyEvent::Enum::NotificationProgressUpdate.AsStr(),

				json!({
					"id": ID,
					"increment": Increment,
					"message": Message,
				}),
			);
		}
	}

	#[cfg(not(feature = "ReactorNotificationProgress"))]
	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&ApplicationHandle,

		SkyEvent::Enum::NotificationProgressUpdate.AsStr(),

		json!({
			"id": ID,
			"increment": Increment,
			"message": Message,
		}),
	);

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"UI:NotificationUpdateProgress",
		),
	)
}

use serde_json::{Value, json};

use tauri::AppHandle;

use Common::IPC::SkyEvent;

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::{ ArgF64::Fn as ArgF64, ArgString::Fn as ArgString };
